# Pocket Edition (Bedrock) support - plan

Status: UI scaffold only (sidebar entry + empty instances page). Nothing launches yet.

## Approach: drive mcpelauncher, don't rewrite it

[mcpelauncher](https://github.com/minecraft-linux/mcpelauncher-manifest) runs the Android build of
Minecraft: Bedrock Edition on Linux and macOS. Its core is a large C++ stack: a custom ELF loader for
Android `.so` files, a bionic libc shim, fake JNI, EGL/GLES windowing and audio shims, plus
Google Play download tooling.

We do **not** port that to Rust:

- **License:** mcpelauncher is GPL-3.0. A Rust translation would be a derivative work, so it
  would have to be GPL-3.0 too. GraveLauncher is MIT. Running the unmodified
  `mcpelauncher-client` binary as a separate process keeps the projects separate.
- **Effort:** reimplementing the loader, libc shim and JNI layer is a multi-month project,
  and it would have to track every Minecraft update the upstream team already handles.

GraveLauncher (Rust) owns the launcher side:

| Area | Owner |
|---|---|
| Sidebar, instances UI, settings | GraveLauncher (Rust) |
| Instance folders / data dirs per instance | GraveLauncher (Rust) |
| Detecting or downloading `mcpelauncher-client` | GraveLauncher (Rust) |
| Version management (APK import / Google Play download) | GraveLauncher (Rust), using the user's own Google Play account |
| Running the game | `mcpelauncher-client` subprocess (`-dg <game dir> -dd <data dir>`) |
| Game output / logs | GraveLauncher reads the subprocess output (reuse Java log view) |

## Requirements and limits

- **Platforms:** Linux (glibc, x86_64/arm64) and macOS. On Windows, Bedrock runs natively from
  the Microsoft Store, so the page should explain that rather than launch anything.
- **Ownership:** the player must own Minecraft on Google Play. Versions are downloaded only with
  their own Google account, or imported from an APK they supply. No unofficial APK sources.
- **Graphics:** OpenGL ES 3.0 is required for 1.20.30 and newer.

## Next steps

1. `backend`: `PocketEditionInstance` config + folder layout under the data dir.
2. `backend`: locate `mcpelauncher-client` on PATH / Flatpak `io.mrarm.mcpelauncher`; setting to override the path.
3. `frontend`: create-instance modal (name, version from imported APK), instance list + card view like Java.
4. `backend`: launch via subprocess, stream output into the existing game-output view.
5. Google Play version download (owned account only).
