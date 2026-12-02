#!/bin/bash
set -e

if [ -z "$1" ]; then
    echo "Missing version argument"
    exit 1
fi

version=${1#v}
export GRAVE_RELEASE_VERSION=$version

sudo apt-get update --yes && sudo apt-get install --yes libssl-dev libdbus-1-dev libx11-xcb1 libxkbcommon-x11-dev pkg-config libseccomp-dev libfontconfig-dev libudev-dev rpm
cargo build --release --frozen --target x86_64-unknown-linux-gnu
strip target/x86_64-unknown-linux-gnu/release/grave_launcher
mkdir -p dist
mv target/x86_64-unknown-linux-gnu/release/grave_launcher dist/GraveLauncher-Linux-x86_64

# Bedrock (Pocket Edition) runtime. Phase 0: build and stage only (target/bedrock-runtime/stage),
# not yet bundled into packages. Failures don't block Java releases unless GRAVE_REQUIRE_BEDROCK_RUNTIME=1.
if [[ "${GRAVE_SKIP_BEDROCK_RUNTIME:-0}" != 1 ]]; then
    if ! scripts/build_bedrock_runtime.sh --install-deps; then
        if [[ "${GRAVE_REQUIRE_BEDROCK_RUNTIME:-0}" == 1 ]]; then
            exit 1
        fi
        echo "::warning::Bedrock runtime build failed; continuing without it"
    fi
fi

cargo install cargo-packager
env -u CARGO_PACKAGER_SIGN_PRIVATE_KEY cargo packager --config '{'\
'  "name": "grave-launcher",'\
'  "outDir": "./dist",'\
'  "formats": ["deb", "appimage"],'\
'  "productName": "GraveLauncher",'\
'  "version": "'"$version"'",'\
'  "identifier": "io.github.amardeeplakshkar.gravelauncher",'\
'  "resources": [],'\
'  "authors": ["Amardeep Lakshkar", "Moulberry"],'\
'  "binaries": [{ "path": "GraveLauncher-Linux-x86_64", "main": true }],'\
'  "icons": ["package/windows_icons/icon_16x16.png", "package/windows_icons/icon_32x32.png", "package/windows_icons/icon_48x48.png", "package/windows_icons/icon_256x256.png"]'\
'}'

# RPM package (Fedora/openSUSE/RHEL-family). RPM versions can't contain '-', so pre-release tags use '~'.
rpm_version=${version//-/\~}
rpmbuild -bb package/linux/grave-launcher.spec \
    --define "_topdir $PWD/target/rpmbuild" \
    --define "_gl_version $rpm_version" \
    --define "_gl_root $PWD" \
    --define "_gl_binary $PWD/dist/GraveLauncher-Linux-x86_64"
mv -f target/rpmbuild/RPMS/x86_64/grave-launcher-*.rpm dist/GraveLauncher-Linux-x86_64.rpm

mv -f dist/GraveLauncher-Linux-x86_64 dist/GraveLauncher-Linux-x86_64-Portable
mv -f 'dist/GraveLauncher-Linux-x86_64_'$version'_x86_64.AppImage' dist/GraveLauncher-Linux-x86_64.AppImage

if [[ -n "$CARGO_PACKAGER_SIGN_PRIVATE_KEY" ]]; then
    cargo packager signer sign dist/GraveLauncher-Linux-x86_64-Portable
    cargo packager signer sign dist/GraveLauncher-Linux-x86_64.AppImage

    echo "{
    \"version\": \"$version\",
    \"downloads\": {
        \"x86_64\": {
            \"executable\": {
                \"download\": \"https://github.com/amardeeplakshkar/GraveLauncher/releases/download/v$version/GraveLauncher-Linux-x86_64-Portable\",
                \"size\": $(wc -c < dist/GraveLauncher-Linux-x86_64-Portable),
                \"sha1\": \"$(sha1sum dist/GraveLauncher-Linux-x86_64-Portable | cut -d ' ' -f 1)\",
                \"sig\": \"$(cat dist/GraveLauncher-Linux-x86_64-Portable.sig)\"
            },
            \"appimage\": {
                \"download\": \"https://github.com/amardeeplakshkar/GraveLauncher/releases/download/v$version/GraveLauncher-Linux-x86_64.AppImage\",
                \"size\": $(wc -c < dist/GraveLauncher-Linux-x86_64.AppImage),
                \"sha1\": \"$(sha1sum dist/GraveLauncher-Linux-x86_64.AppImage | cut -d ' ' -f 1)\",
                \"sig\": \"$(cat dist/GraveLauncher-Linux-x86_64.AppImage.sig)\"
            }
        }
    }
}" > dist/update_manifest_linux.json

    rm dist/*.sig
fi
