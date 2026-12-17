#!/bin/sh
# Packs target/release/gesit as an application in a disk image, into out/.
# Runs on a Mac; needs rsvg-convert (brew install librsvg).
#
# The signature is ad hoc: it lets the program start on Apple Silicon, and
# does not tell macOS who made it. That takes an Apple developer account.
set -eu
cd "$(dirname "$0")/.."

version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
app="$work/image/Gesit.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$work/gesit.iconset" out

install -m 755 target/release/gesit "$app/Contents/MacOS/gesit"
install -m 644 LICENSE "$app/Contents/Resources/LICENSE"
mkdir -p "$app/Contents/Resources/companion"
cp -R companion/browser "$app/Contents/Resources/companion/"
sed "s/@VERSION@/$version/g" packaging/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"

for size in 16 32 128 256 512; do
    double=$((size * 2))
    rsvg-convert -w "$size" -h "$size" assets/gesit.svg -o "$work/gesit.iconset/icon_${size}x${size}.png"
    rsvg-convert -w "$double" -h "$double" assets/gesit.svg -o "$work/gesit.iconset/icon_${size}x${size}@2x.png"
done
iconutil -c icns "$work/gesit.iconset" -o "$app/Contents/Resources/gesit.icns"

codesign --force --sign - --identifier io.github.azvyae.gesit "$app"
codesign --verify --strict --verbose=2 "$app"

ln -s /Applications "$work/image/Applications"
hdiutil create -volname Gesit -srcfolder "$work/image" -format UDZO -ov out/gesit-macos-arm64.dmg
ls -l out
