#!/bin/sh
# Builds Gesit for Windows on Linux, with its icon, and packs the installer
# into out/. Needs MinGW-w64, rsvg-convert, icotool and makensis.
set -eu
cd "$(dirname "$0")/.."

version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
work="$PWD/target/windows-package"
mkdir -p "$work" out

for size in 16 24 32 48 64 128 256; do
    rsvg-convert -w "$size" -h "$size" assets/gesit.svg -o "$work/$size.png"
done
icotool -c -o "$work/gesit.ico" "$work"/*.png
echo "1 ICON \"$work/gesit.ico\"" > "$work/gesit.rc"
x86_64-w64-mingw32-windres "$work/gesit.rc" -O coff -o "$work/icon.res"

cargo rustc --release --locked --target x86_64-pc-windows-gnu \
    --bin gesit -- -C link-arg="$work/icon.res"

makensis -V2 -WX "-DVERSION=$version" \
    "-DPROGRAM=$PWD/target/x86_64-pc-windows-gnu/release/gesit.exe" \
    "-DCOMPANION=$PWD/companion/browser" \
    "-DICON=$work/gesit.ico" "-DOUT=$PWD/out/gesit-windows-x64.exe" packaging/windows.nsi
ls -l out
