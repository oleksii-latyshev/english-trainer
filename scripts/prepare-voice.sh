#!/bin/sh
set -eu
# Pinned runtime only: the voice model is not bundled, the app downloads it (scripts/fetch-voice-model.sh fetches it for tests).
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
DEST="$ROOT/src-tauri/binaries/natural-voice"
CACHE="${TMPDIR:-/tmp}/english-trainer-voice-assets"
mkdir -p "$CACHE" "$DEST"
fetch() {
  name="$1" hash="$2" url="$3"
  if [ ! -f "$CACHE/$name" ]; then
    curl --fail --location --retry 2 "$url" -o "$CACHE/$name.partial"
    mv "$CACHE/$name.partial" "$CACHE/$name"
  fi
  printf '%s  %s\n' "$hash" "$CACHE/$name" | shasum -a 256 -c -
}
fetch runtime.tar.bz2 b10e5c7e2c30ea03de9c442655d14860d9edc475c6251d58a8f5f06e913a1d56 https://github.com/k2-fsa/sherpa-onnx/releases/download/v1.13.8/sherpa-onnx-v1.13.8-osx-arm64-shared.tar.bz2
RUNTIME="$CACHE/sherpa-onnx-v1.13.8-osx-arm64-shared"
if [ ! -f "$RUNTIME/lib/libsherpa-onnx-c-api.dylib" ] || [ ! -e "$RUNTIME/lib/libonnxruntime.dylib" ]; then
  rm -rf "$RUNTIME"
  tar -xjf "$CACHE/runtime.tar.bz2" -C "$CACHE"
fi
rm -rf "$DEST/model"
mkdir -p "$DEST/lib"
cp "$RUNTIME/lib/libsherpa-onnx-c-api.dylib" "$DEST/lib/"
cp -L "$RUNTIME/lib/libonnxruntime.dylib" "$DEST/lib/"
cp -R "$ROOT/src-tauri/voice/licenses" "$DEST/"
xcrun clang++ -std=c++17 -O2 -arch arm64 -mmacosx-version-min=14.0 \
  -I"$RUNTIME/include" \
  "$ROOT/src-tauri/voice/Speech.cpp" -L"$DEST/lib" -lsherpa-onnx-c-api \
  -Wl,-rpath,@executable_path/lib -o "$DEST/speech"
for file in "$DEST/lib/"*.dylib "$DEST/speech"; do codesign --force --sign - "$file"; done
