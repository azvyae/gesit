#!/bin/sh
# Packs target/release/gesit as .deb, .rpm and .AppImage into out/.
# The tools are fixed releases, checked before they are run.
set -eu
cd "$(dirname "$0")/.."

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
export VERSION
tools="$(mktemp -d)"
trap 'rm -rf "$tools"' EXIT
mkdir -p out

fetch() { # url sha256 file
    curl -fsSL --retry 3 -o "$tools/$3" "$1"
    echo "$2  $tools/$3" | sha256sum -c --quiet
}
fetch https://github.com/goreleaser/nfpm/releases/download/v2.49.0/nfpm_2.49.0_Linux_x86_64.tar.gz \
    2afaa5ffb5e3493402e31e7c67a5a1fb42133e3f66fc315ca0051934125561c7 nfpm.tar.gz
fetch https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage \
    ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0 appimagetool
fetch https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64 \
    2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d runtime

tar -xzf "$tools/nfpm.tar.gz" -C "$tools" nfpm
"$tools/nfpm" package -f packaging/nfpm.yaml -p deb -t out/gesit-linux-x64.deb
"$tools/nfpm" package -f packaging/nfpm.yaml -p rpm -t out/gesit-linux-x64.rpm

app="$tools/Gesit.AppDir"
install -Dm755 target/release/gesit "$app/usr/bin/gesit"
install -Dm644 LICENSE "$app/usr/share/doc/gesit/copyright"
mkdir -p "$app/usr/share/gesit/companion"
cp -R companion/browser "$app/usr/share/gesit/companion/"
install -m755 packaging/AppRun "$app/AppRun"
install -m644 packaging/gesit.desktop "$app/gesit.desktop"
install -m644 assets/gesit.svg "$app/gesit.svg"
ln -s gesit.svg "$app/.DirIcon"
chmod +x "$tools/appimagetool"
# Extract and run: a build machine has no FUSE.
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$tools/appimagetool" --no-appstream \
    --runtime-file "$tools/runtime" "$app" out/gesit-linux-x64.AppImage
ls -l out
