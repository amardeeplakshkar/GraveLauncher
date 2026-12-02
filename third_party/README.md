# third_party

## mcpelauncher (Bedrock runtime)

GraveLauncher bundles the `mcpelauncher-client` program, built from source, to run Minecraft: Bedrock
(Android build). It is GPL-3.0 and ships as a **separate program**: GraveLauncher only starts it as a
subprocess and passes command-line arguments. See [THIRD_PARTY.md](../THIRD_PARTY.md).

- Pin: [`mcpelauncher.pin`](mcpelauncher.pin) (tag `v1.8.7`, commit `fb58aa2`)
- Build: `scripts/build_bedrock_runtime.sh` (output in `target/bedrock-runtime/stage/`)

### Registering the submodule (one-time, from a local clone)

The pin lives in `mcpelauncher.pin`. To also track it as a git submodule at the same commit:

```bash
git submodule add -b ng https://github.com/minecraft-linux/mcpelauncher-manifest.git third_party/mcpelauncher
git -C third_party/mcpelauncher checkout fb58aa2dbd966573844fc3fe53dadcddb6719009
git add .gitmodules third_party/mcpelauncher
git commit -m "Pin mcpelauncher submodule at v1.8.7"
```

The build script uses `third_party/mcpelauncher` when it exists (and checks it matches the pin);
otherwise it clones the pinned commit into `target/bedrock-runtime/src`.

### Patches

Any change we make to mcpelauncher must be published under GPL-3.0. Keep patches in
`third_party/patches/mcpelauncher/` (applied by the build script, none yet).
