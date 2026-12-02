# Third-party software

GraveLauncher itself is MIT-licensed (see [LICENSE](LICENSE)). It is a fork of
[Pandora Launcher](https://github.com/Moulberry/PandoraLauncher) by Moulberry (MIT).

Rust crate dependencies are vendored under `vendor/` with their own license files.

## Bundled Bedrock runtime: mcpelauncher

Pocket Edition support bundles `mcpelauncher-client`, built from
[minecraft-linux/mcpelauncher-manifest](https://github.com/minecraft-linux/mcpelauncher-manifest)
at tag **v1.8.7**, commit `fb58aa2dbd966573844fc3fe53dadcddb6719009`
(pin: [`third_party/mcpelauncher.pin`](third_party/mcpelauncher.pin)).

- **License of the combined program: GPL-3.0** (the manifest's `LICENSE`). The runtime is a separate
  executable; GraveLauncher only starts it as a subprocess with command-line arguments and reads
  its output. No GPL code is linked into or copied into GraveLauncher's Rust crates.
- **Obligations when shipping it:** include the GPL-3.0 text with the runtime, publish the exact
  corresponding source for each shipped build (pinned commit plus build script and any patches), and
  credit the minecraft-linux project.
- **Game files are never bundled.** Minecraft's own libraries (including FMOD, `libfmod.so`) come from
  the player's APK. GraveLauncher does not host or redistribute APKs or game assets.

### Submodule audit (as of 2026-12-02, pinned commits)

License = license file found in the submodule repository (default branch). "None (GPL-3.0 via manifest)"
means the repository has no license file of its own; it is treated as covered by the manifest's
GPL-3.0 until upstream says otherwise.

| Submodule | Repository | Pinned | License | Built in our config |
|---|---|---|---|---|
| mcpelauncher-client | minecraft-linux/mcpelauncher-client | `78904982c13d` | None (GPL-3.0 via manifest) | Yes |
| mcpelauncher-core | minecraft-linux/mcpelauncher-core | `8ada1e6c5dd1` | None (GPL-3.0 via manifest) | Yes |
| mcpelauncher-common | minecraft-linux/mcpelauncher-common | `d25a7e9e97a1` | None (GPL-3.0 via manifest) | Yes |
| libc-shim | minecraft-linux/libc-shim | `ff7303254cb7` | None (GPL-3.0 via manifest) | Yes |
| mcpelauncher-linker | minecraft-linux/mcpelauncher-linker | `1ac3ea6c1cf4` | MIT | Yes |
| libjnivm | ChristopherHX/libjnivm | `f24b98c198fc` | MIT | Yes |
| minecraft-imported-symbols | minecraft-linux/minecraft-imported-symbols | `05e670dd6091` | None (GPL-3.0 via manifest) | Yes |
| android-support-headers | minecraft-linux/android-support-headers | `6c4fe11f8a4a` | None (GPL-3.0 via manifest) | Yes |
| mcpelauncher-linux-bin | minecraft-linux/mcpelauncher-linux-bin | `4eddeb017e0f` | SQLite (public domain) `libsqliteX.so`; repo also carries an FMOD EULA file but no FMOD binaries | Linux |
| mcpelauncher-mac-bin | minecraft-linux/mcpelauncher-mac-bin | `24794e34aaf1` | None (GPL-3.0 via manifest) | macOS |
| osx-elf-header | minecraft-linux/osx-elf-header | `c08b775e59f8` | None (GPL-3.0 via manifest) | macOS |
| epoll-shim | minecraft-linux/epoll-shim | `88650b21c97a` | MIT | macOS |
| mcpelauncher-errorwindow | minecraft-linux/mcpelauncher-errorwindow | `ee3a95d16073` | None (GPL-3.0 via manifest) | Library only (Qt UI off) |
| mcpelauncher-apkinfo | minecraft-linux/mcpelauncher-apkinfo | `b2f376054545` | MIT | Yes |
| axml-parser | MCMrARM/axml-parser | `e5d26109797c` | MIT | Yes |
| game-window | minecraft-linux/game-window | `d073c2aace15` | MIT | Yes |
| eglut | minecraft-linux/eglut | `c786200d744d` | MIT | Depends on window backend |
| linux-gamepad | MCMrARM/linux-gamepad | `68d75a74f80a` | MIT | Linux |
| file-picker | minecraft-linux/file-picker | `32da109b9e65` | MIT | Yes |
| simple-ipc | MCMrARM/simple-ipc | `e71fdbdb8650` | MIT | Yes |
| daemon-utils | minecraft-linux/daemon-utils | `5b1f1bba4b36` | MIT | Yes |
| msa-daemon-client | minecraft-linux/msa-daemon-client | `ceb3857508d8` | MIT | Yes |
| cll-telemetry | minecraft-linux/cll-telemetry | `3f991cb324c8` | MIT | Yes |
| logger | minecraft-linux/logger | `6cd91de7228b` | Unlicense | Yes |
| base64 | minecraft-linux/base64 | `683817e87a60` | Unlicense | Yes |
| file-util | minecraft-linux/file-util | `47193f42d10f` | Unlicense | Yes |
| properties-parser | minecraft-linux/properties-parser | `5210d2e139de` | Unlicense | Yes |
| arg-parser | minecraft-linux/arg-parser | `ba9f5e2e42fd` | Unlicense | Yes |
| sdl3 | libsdl-org/SDL | `483e79bf82fa` | Zlib | Yes (`GAMEWINDOW_SYSTEM=SDL3`) |
| imgui | ocornut/imgui | `a0bfbe4d8f6d` | MIT | Yes |
| mcpelauncher-webview | freundTech/mcpelauncher-webview | `cbd635c19118` | None (GPL-3.0 via manifest) | **No** (needs Qt WebEngine; `BUILD_UI=OFF`) |

### Downloaded during the build

| Component | Source | License |
|---|---|---|
| curl 8.x (`USE_OWN_CURL=ON`) | curl.se | curl (MIT-style) |
| nlohmann/json 3.7.3 | github.com/nlohmann/json | MIT |
| GLFW (minecraft-linux fork) | github.com/minecraft-linux/glfw | Zlib (only if the GLFW backend is used) |
| SDL_GameControllerDB (`USE_GAMECONTROLLERDB=ON`) | github.com/gabomdq/SDL_GameControllerDB | Zlib |
| snmalloc 0.6.1 | github.com/microsoft/snmalloc | MIT (off by default) |

### Open items

- Ask upstream to confirm the license of the submodules without a license file (listed above as GPL-3.0 via manifest).
- Xbox Live sign-in: upstream uses `mcpelauncher-webview` (Qt WebEngine). It is not built in Phase 0;
  decide in Phase 1 whether to bundle it or provide sign-in another way.
- FMOD: no FMOD binaries are bundled; the game's own `libfmod.so` from the player's APK is used.
