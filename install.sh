#!/bin/sh
# Builds Gesit from this checkout and installs it for the current user.
set -eu

if ! command -v cargo >/dev/null 2>&1; then
    echo "Gesit is built with Rust. Install it from https://rustup.rs and run this again." >&2
    exit 1
fi

cd "$(dirname "$0")"
bin="${GESIT_BIN_DIR:-$HOME/.local/bin}"

cargo build --release --locked

# A Gesit that is running is the old version: stop it, so that the next
# launch is the new one. `gesit quit` never starts Gesit.
was_running=0
if [ -x "$bin/gesit" ] && "$bin/gesit" status >/dev/null 2>&1 </dev/null; then
    was_running=1
    "$bin/gesit" quit >/dev/null 2>&1 </dev/null || true
fi

mkdir -p "$bin"
install -m 755 target/release/gesit "$bin/gesit"
echo "Installed $bin/gesit"

case ":$PATH:" in
    *":$bin:"*) ;;
    *) echo "Note: $bin is not on your PATH." ;;
esac

"$bin/gesit" setup

if [ "$was_running" = "1" ]; then
    echo
    echo "Gesit was running and has been stopped: open it again from the application menu to use this version."
fi
