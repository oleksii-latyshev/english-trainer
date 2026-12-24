#!/bin/sh
# Builds the whisper.cpp helpers (whisper-server.exe, whisper-cli.exe and their DLLs) with the Vulkan backend at
# the tag pinned in whisper-pin.sh, into src-tauri/resources/whisper-windows/vulkan. Run from Git Bash in a Visual
# Studio developer environment with VULKAN_SDK set (scripts/install-vulkan-sdk-windows.sh). The helpers import
# vulkan-1.dll, which ships with GPU drivers and is never bundled; a PC without it fails to start this build and
# the app falls back to the CPU build.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
. "$ROOT/scripts/whisper-pin.sh"
: "${VULKAN_SDK:?VULKAN_SDK is not set; run scripts/install-vulkan-sdk-windows.sh}"
DEST="$ROOT/src-tauri/resources/whisper-windows/vulkan"
WORK="${WHISPER_BUILD_DIR:-${RUNNER_TEMP:-${TMPDIR:-/tmp}}/whisper-vulkan-build}"
rm -rf "$WORK"
mkdir -p "$WORK"
git clone --quiet --depth 1 --branch "$TAG" "https://github.com/ggml-org/whisper.cpp.git" "$WORK/src"
actual=$(git -C "$WORK/src" rev-parse HEAD)
if [ "$actual" != "$COMMIT" ]; then
  echo "whisper.cpp $TAG is commit $actual, expected $COMMIT" >&2
  exit 1
fi
SRC=$(cygpath -m "$WORK/src")
BUILD=$(cygpath -m "$WORK/build")
cmake -S "$SRC" -B "$BUILD" -G Ninja -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=ON -DGGML_VULKAN=ON \
  -DWHISPER_BUILD_EXAMPLES=ON -DWHISPER_BUILD_SERVER=ON -DWHISPER_BUILD_TESTS=OFF -DWHISPER_SDL2=OFF
cmake --build "$BUILD" --target whisper-server whisper-cli
rm -rf "$DEST"
mkdir -p "$DEST"
cp "$WORK/build/bin/whisper-server.exe" "$WORK/build/bin/whisper-cli.exe" "$DEST/"
cp "$WORK/build/bin/"*.dll "$DEST/"
test -f "$DEST/whisper-server.exe"
test -f "$DEST/whisper-cli.exe"
echo "whisper $TAG (Vulkan) ready in $DEST"
