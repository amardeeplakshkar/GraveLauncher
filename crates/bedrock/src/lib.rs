//! Minecraft: Bedrock (Pocket Edition) runtime abstraction.
//!
//! GraveLauncher owns instances, versions and UI. Running the game is delegated to a
//! [`BedrockRuntime`]. For v1 that is [`McpelauncherRuntime`], which starts the bundled
//! `mcpelauncher-client` (GPL-3.0) as a separate process. A native Rust runtime can implement
//! the same trait later without touching the rest of the launcher.

use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

mod mcpelauncher;

pub use mcpelauncher::{EXECUTABLE_NAME as MCPELAUNCHER_EXECUTABLE, McpelauncherRuntime};

/// A located runtime on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeInstall {
    /// Root of the staged runtime (contains `bin/`, `licenses/`, `SOURCE.txt`).
    pub root: PathBuf,
    /// The executable that runs the game.
    pub executable: PathBuf,
}

/// Everything needed to start one Bedrock instance.
#[derive(Debug, Clone, Default)]
pub struct LaunchRequest {
    /// Extracted game version (native libs + assets), shared between instances.
    pub game_dir: PathBuf,
    /// Per-instance data directory (worlds, packs, settings).
    pub data_dir: PathBuf,
    /// Optional cache directory.
    pub cache_dir: Option<PathBuf>,
    /// Initial window size in pixels.
    pub window_size: Option<(u32, u32)>,
    /// Texture rewrite needed for Minecraft 1.16.210 - 1.17.4x.
    pub texture_patch: bool,
    /// Force an OpenGL ES surface instead of the desktop GL core patch.
    pub force_opengles: bool,
    /// Disable the game's FMOD audio library.
    pub disable_fmod: bool,
    /// Extra runtime arguments, appended as-is.
    pub extra_args: Vec<OsString>,
    /// Extra environment variables (for example `LIBGL_ALWAYS_SOFTWARE=1`).
    pub env: Vec<(OsString, OsString)>,
}

#[derive(Debug)]
pub enum RuntimeError {
    /// The runtime cannot run on this operating system.
    UnsupportedPlatform(&'static str),
    /// No runtime executable was found in any of the searched locations.
    NotFound { searched: Vec<PathBuf> },
    /// The launch request is missing required values.
    InvalidRequest(&'static str),
    Io(std::io::Error),
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RuntimeError::UnsupportedPlatform(reason) => write!(f, "unsupported platform: {reason}"),
            RuntimeError::NotFound { searched } => {
                write!(f, "Bedrock runtime not found (searched {} locations)", searched.len())
            },
            RuntimeError::InvalidRequest(reason) => write!(f, "invalid launch request: {reason}"),
            RuntimeError::Io(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for RuntimeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            RuntimeError::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for RuntimeError {
    fn from(err: std::io::Error) -> Self {
        RuntimeError::Io(err)
    }
}

/// A program that can run Minecraft: Bedrock (Android build) for GraveLauncher.
pub trait BedrockRuntime: Send + Sync {
    /// Short identifier, used in logs and settings.
    fn name(&self) -> &'static str;

    /// Returns an error if this runtime cannot work on the current OS.
    fn check_platform(&self) -> Result<(), RuntimeError>;

    /// Finds the runtime on disk.
    fn locate(&self) -> Result<RuntimeInstall, RuntimeError>;

    /// Builds the command for a launch without starting it.
    fn command(&self, install: &RuntimeInstall, request: &LaunchRequest) -> Result<Command, RuntimeError>;

    /// Starts the game with piped stdout/stderr so the launcher can show logs.
    fn launch(&self, install: &RuntimeInstall, request: &LaunchRequest) -> Result<Child, RuntimeError> {
        let mut command = self.command(install, request)?;
        command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        Ok(command.spawn()?)
    }
}
