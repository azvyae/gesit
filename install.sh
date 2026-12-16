#!/bin/sh
# Builds Gesit from this checkout and installs it for the current user.
set -eu

if ! command -v cargo >/dev/null 2>&1; then
    echo "Gesit is built with Rust. Install it from https://rustup.rs and run this again." >&2
    exit 1
fi

cd "$(dirname "$0")"
bin="${GESIT_BIN_DIR:-$HOME/.local/bin}"

# Speech to text is built in (whisper.cpp), which takes cmake and a C++
# compiler to build. GESIT_NO_LOCAL_STT=1 leaves it out.
features=""
if [ "${GESIT_NO_LOCAL_STT:-}" = "1" ]; then
    features="--no-default-features"
    echo "Building without built-in speech to text."
else
    missing=""
    command -v cmake >/dev/null 2>&1 || missing="$missing cmake"
    command -v c++ >/dev/null 2>&1 || missing="$missing g++"
    if [ -n "$missing" ]; then
        echo "Gesit's built-in speech to text needs these to build:$missing" >&2
        echo "  Debian, Ubuntu:  sudo apt install cmake g++" >&2
        echo "  Fedora:          sudo dnf install cmake gcc-c++" >&2
        echo "  Arch:            sudo pacman -S cmake gcc" >&2
        echo "  macOS:           xcode-select --install && brew install cmake" >&2
        echo "Or build without it; voice then needs another speech engine from the settings:" >&2
        echo "  GESIT_NO_LOCAL_STT=1 ./install.sh" >&2
        exit 1
    fi
fi

# Whisper runs on the graphics card when it is built for it:
# GESIT_GPU=vulkan (any card), cuda (NVIDIA) or metal (Apple Silicon, where
# it is the default). GESIT_GPU=none leaves it out. The other speech engines
# need none of this: their own servers bring it.
gpu="${GESIT_GPU:-}"
if [ -z "$gpu" ] && [ "$(uname -s)" = "Darwin" ] && [ "$(uname -m)" = "arm64" ]; then
    gpu="metal"
fi
case "$gpu" in
    "" | none) gpu="" ;;
    vulkan | cuda | metal) ;;
    *)
        echo "GESIT_GPU is vulkan, cuda, metal or none, not \"$gpu\"." >&2
        exit 1
        ;;
esac
if [ -n "$gpu" ] && [ -n "$features" ]; then
    echo "GESIT_GPU is for Whisper, which GESIT_NO_LOCAL_STT=1 leaves out: ignoring it."
    gpu=""
fi
if [ "$gpu" = "vulkan" ]; then
    missing=""
    command -v glslc >/dev/null 2>&1 || missing="$missing glslc"
    if [ -z "${VULKAN_SDK:-}" ] && [ ! -f /usr/include/vulkan/vulkan.h ]; then
        missing="$missing vulkan-headers"
    fi
    if [ -n "$missing" ]; then
        echo "Whisper on the graphics card through Vulkan needs these to build:$missing" >&2
        echo "  Debian, Ubuntu:  sudo apt install libvulkan-dev glslc" >&2
        echo "  Fedora:          sudo dnf install vulkan-loader-devel vulkan-headers glslc" >&2
        echo "  Arch:            sudo pacman -S vulkan-headers vulkan-icd-loader shaderc" >&2
        echo "Or set VULKAN_SDK to an unpacked Vulkan SDK with glslc on your PATH." >&2
        exit 1
    fi
fi
if [ -n "$gpu" ]; then
    features="--features $gpu"
    echo "Building Whisper for the graphics card ($gpu). GESIT_GPU=none leaves that out."
fi

# Whisper's Metal code asks which macOS it is on through the compiler's own
# library, which Rust leaves out when it links.
if [ "$gpu" = "metal" ]; then
    export RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=$(clang --print-resource-dir)/lib/darwin/libclang_rt.osx.a"
fi

# shellcheck disable=SC2086  # $features is empty or one or two words
cargo build --release --locked $features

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
