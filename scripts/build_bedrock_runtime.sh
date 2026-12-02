#!/bin/bash
# Builds the bundled Bedrock (Pocket Edition) runtime: mcpelauncher-client from the pinned
# mcpelauncher-manifest source. GPL-3.0, shipped as a separate program (see THIRD_PARTY.md).
#
# Usage: scripts/build_bedrock_runtime.sh [--install-deps] [--jobs N]
#
# Output (staged, not yet bundled into packages):
#   target/bedrock-runtime/stage/bin/mcpelauncher-client   (+ any installed support files)
#   target/bedrock-runtime/stage/licenses/mcpelauncher/COPYING
#   target/bedrock-runtime/stage/SOURCE.txt                (exact source pin for GPL compliance)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

# shellcheck source=../third_party/mcpelauncher.pin
source third_party/mcpelauncher.pin

INSTALL_DEPS=0
JOBS="$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 2)"
while [[ $# -gt 0 ]]; do
    case "$1" in
        --install-deps) INSTALL_DEPS=1 ;;
        --jobs) JOBS="$2"; shift ;;
        *) echo "Unknown argument: $1" >&2; exit 1 ;;
    esac
    shift
done

OUT="$ROOT/target/bedrock-runtime"
BUILD="$OUT/build"
STAGE="$OUT/stage"

if [[ "$INSTALL_DEPS" == 1 ]]; then
    case "$(uname -s)" in
        Linux)
            # Build deps for mcpelauncher-client with BUILD_UI=OFF and the SDL3 window backend.
            sudo apt-get update --yes
            sudo apt-get install --yes git cmake ninja-build pkg-config clang \
                libssl-dev zlib1g-dev libpng-dev libuv1-dev libzip-dev \
                libx11-dev libxext-dev libxrandr-dev libxcursor-dev libxi-dev libxfixes-dev \
                libxss-dev libxtst-dev libxkbcommon-dev libxinerama-dev \
                libegl1-mesa-dev libgles2-mesa-dev libgl1-mesa-dev \
                libpulse-dev libasound2-dev libudev-dev libevdev-dev
            ;;
        Darwin)
            brew install cmake ninja pkg-config libpng libuv libzip openssl
            ;;
    esac
fi

# Source: prefer the git submodule if it has been registered, otherwise clone the pinned commit.
if [[ -e third_party/mcpelauncher/.git ]]; then
    SRC="$ROOT/third_party/mcpelauncher"
    HEAD="$(git -C "$SRC" rev-parse HEAD)"
    if [[ "$HEAD" != "$MCPELAUNCHER_COMMIT" && "${GRAVE_ALLOW_UNPINNED_BEDROCK:-0}" != 1 ]]; then
        echo "third_party/mcpelauncher is at $HEAD but the pin is $MCPELAUNCHER_COMMIT." >&2
        echo "Update third_party/mcpelauncher.pin or set GRAVE_ALLOW_UNPINNED_BEDROCK=1." >&2
        exit 1
    fi
    git -C "$SRC" submodule update --init --recursive
else
    SRC="$OUT/src"
    if [[ ! -e "$SRC/.git" ]] || [[ "$(git -C "$SRC" rev-parse HEAD)" != "$MCPELAUNCHER_COMMIT" ]]; then
        rm -rf "$SRC"
        mkdir -p "$SRC"
        git -C "$SRC" init --quiet
        git -C "$SRC" remote add origin "$MCPELAUNCHER_REPO"
        git -C "$SRC" fetch --quiet --depth 1 origin "$MCPELAUNCHER_COMMIT"
        git -C "$SRC" checkout --quiet FETCH_HEAD
    fi
    git -C "$SRC" submodule update --init --recursive --depth 1 \
        || git -C "$SRC" submodule update --init --recursive
fi

# Local patches (must be published under GPL-3.0 with the release source).
PATCH_DIR="$ROOT/third_party/patches/mcpelauncher"
if compgen -G "$PATCH_DIR/*.patch" > /dev/null; then
    for patch in "$PATCH_DIR"/*.patch; do
        if git -C "$SRC" apply --check "$patch" 2>/dev/null; then
            echo "Applying $(basename "$patch")"
            git -C "$SRC" apply "$patch"
        fi
    done
fi

GENERATOR=()
if command -v ninja > /dev/null; then GENERATOR=(-G Ninja); fi

CC="${CC:-clang}" CXX="${CXX:-clang++}" cmake -S "$SRC" -B "$BUILD" "${GENERATOR[@]}" -Wno-dev \
    -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_INSTALL_PREFIX=/ \
    -DBUILD_CLIENT=ON \
    -DBUILD_UI=OFF \
    -DBUILD_WEBVIEW=OFF \
    -DENABLE_QT_ERROR_UI=OFF \
    -DENABLE_DEV_PATHS=OFF \
    -DGAMEWINDOW_SYSTEM=SDL3 \
    -DJNI_USE_JNIVM=ON
cmake --build "$BUILD" --parallel "$JOBS"

rm -rf "$STAGE"
DESTDIR="$STAGE" cmake --install "$BUILD"

if [[ ! -x "$STAGE/bin/mcpelauncher-client" ]]; then
    echo "Build finished but $STAGE/bin/mcpelauncher-client is missing." >&2
    exit 1
fi
strip "$STAGE/bin/mcpelauncher-client" 2>/dev/null || true

mkdir -p "$STAGE/licenses/mcpelauncher"
cp "$SRC/LICENSE" "$STAGE/licenses/mcpelauncher/COPYING"
cat > "$STAGE/SOURCE.txt" <<EOF
This directory contains mcpelauncher-client, licensed under the GNU GPL v3 (see licenses/mcpelauncher/COPYING).
Source: $MCPELAUNCHER_REPO
Tag: $MCPELAUNCHER_TAG
Commit: $MCPELAUNCHER_COMMIT (with submodules at their recorded commits)
Build script: scripts/build_bedrock_runtime.sh in https://github.com/amardeeplakshkar/GraveLauncher
EOF

echo "Bedrock runtime staged in $STAGE"
