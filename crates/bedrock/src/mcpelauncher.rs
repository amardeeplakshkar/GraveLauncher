//! [`BedrockRuntime`] backed by the bundled `mcpelauncher-client` (GPL-3.0, separate process).
//!
//! Only command-line arguments, files and stdout/stderr cross the process boundary.
//! Do not link or copy mcpelauncher code into this crate (see THIRD_PARTY.md).

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{BedrockRuntime, LaunchRequest, RuntimeError, RuntimeInstall};

/// Name of the runtime executable inside `<root>/bin/`.
pub const EXECUTABLE_NAME: &str = "mcpelauncher-client";

/// Environment variable that points at a staged runtime root (useful in development).
pub const RUNTIME_DIR_ENV: &str = "GRAVE_BEDROCK_RUNTIME_DIR";

#[derive(Debug, Clone, Default)]
pub struct McpelauncherRuntime {
    /// Explicit runtime root, checked before any default location.
    pub override_root: Option<PathBuf>,
}

impl McpelauncherRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_root(root: impl Into<PathBuf>) -> Self {
        Self { override_root: Some(root.into()) }
    }

    /// Runtime roots in search order.
    pub fn candidate_roots(&self) -> Vec<PathBuf> {
        let mut roots = Vec::new();
        if let Some(root) = &self.override_root {
            roots.push(root.clone());
        }
        if let Some(root) = std::env::var_os(RUNTIME_DIR_ENV) {
            roots.push(PathBuf::from(root));
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(exe_dir) = exe.parent() {
                // Portable / AppImage: next to the launcher binary.
                roots.push(exe_dir.join("bedrock-runtime"));
                // RPM / deb: /usr/bin/grave-launcher -> /usr/libexec/grave-launcher/bedrock-runtime
                roots.push(exe_dir.join("../libexec/grave-launcher/bedrock-runtime"));
                // macOS app bundle: Contents/MacOS -> Contents/Resources
                roots.push(exe_dir.join("../Resources/bedrock-runtime"));
            }
        }
        // Development builds: output of scripts/build_bedrock_runtime.sh
        roots.push(PathBuf::from("target/bedrock-runtime/stage"));
        roots
    }
}

fn executable_in(root: &Path) -> PathBuf {
    root.join("bin").join(EXECUTABLE_NAME)
}

impl BedrockRuntime for McpelauncherRuntime {
    fn name(&self) -> &'static str {
        "mcpelauncher"
    }

    fn check_platform(&self) -> Result<(), RuntimeError> {
        if cfg!(any(target_os = "linux", target_os = "macos")) {
            Ok(())
        } else {
            Err(RuntimeError::UnsupportedPlatform(
                "mcpelauncher runs on Linux and macOS only; on Windows use the Microsoft Store version of Bedrock",
            ))
        }
    }

    fn locate(&self) -> Result<RuntimeInstall, RuntimeError> {
        self.check_platform()?;
        let roots = self.candidate_roots();
        for root in &roots {
            let executable = executable_in(root);
            if executable.is_file() {
                return Ok(RuntimeInstall { root: root.clone(), executable });
            }
        }
        Err(RuntimeError::NotFound { searched: roots.iter().map(|root| executable_in(root)).collect() })
    }

    fn command(&self, install: &RuntimeInstall, request: &LaunchRequest) -> Result<Command, RuntimeError> {
        if request.game_dir.as_os_str().is_empty() {
            return Err(RuntimeError::InvalidRequest("game_dir is empty"));
        }
        if request.data_dir.as_os_str().is_empty() {
            return Err(RuntimeError::InvalidRequest("data_dir is empty"));
        }

        let mut command = Command::new(&install.executable);
        command.arg("-dg").arg(&request.game_dir);
        command.arg("-dd").arg(&request.data_dir);
        if let Some(cache_dir) = &request.cache_dir {
            command.arg("-dc").arg(cache_dir);
        }
        if let Some((width, height)) = request.window_size {
            command.arg("-ww").arg(width.to_string());
            command.arg("-wh").arg(height.to_string());
        }
        if request.texture_patch {
            command.arg("-tp");
        }
        if request.force_opengles {
            command.arg("-fes");
        }
        if request.disable_fmod {
            command.arg("-df");
        }
        command.args(&request.extra_args);
        for (key, value) in &request.env {
            command.env(key, value);
        }
        Ok(command)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn install() -> RuntimeInstall {
        RuntimeInstall {
            root: PathBuf::from("/rt"),
            executable: PathBuf::from("/rt/bin/mcpelauncher-client"),
        }
    }

    #[test]
    fn builds_expected_args() {
        let request = LaunchRequest {
            game_dir: PathBuf::from("/versions/1.21.73"),
            data_dir: PathBuf::from("/instances/survival"),
            window_size: Some((1280, 720)),
            texture_patch: true,
            ..Default::default()
        };
        let command = McpelauncherRuntime::new().command(&install(), &request).unwrap();
        let args: Vec<String> = command.get_args().map(|arg| arg.to_string_lossy().into_owned()).collect();
        assert_eq!(
            args,
            ["-dg", "/versions/1.21.73", "-dd", "/instances/survival", "-ww", "1280", "-wh", "720", "-tp"]
        );
    }

    #[test]
    fn rejects_missing_dirs() {
        let result = McpelauncherRuntime::new().command(&install(), &LaunchRequest::default());
        assert!(matches!(result, Err(RuntimeError::InvalidRequest(_))));
    }
}
