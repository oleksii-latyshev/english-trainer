#!/bin/sh
# Fetches the natural voice model (pinned release archive, SHA-256 checked) into a build cache and prints
# the unpacked model folder on the last line. The model is never bundled: the app downloads it itself
# (src-tauri/src/voice/domain/model_source.rs pins the same archive). Smoke tests and benchmarks use this copy.
set -eu
NAME=sherpa-onnx-supertonic-3-tts-int8-2026-05-11
SHA256=82fa96f91c4ef8abaae3a14a3f4153facf88bed821d1f7331cec2700f432c427
URL="https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/$NAME.tar.bz2"
CACHE="${VOICE_MODEL_CACHE:-${RUNNER_TEMP:-${TMPDIR:-/tmp}}/english-trainer-voice-model}"
mkdir -p "$CACHE"
sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1 | tr -d '\\'; else shasum -a 256 "$1" | cut -d' ' -f1; fi
}
ARCHIVE="$CACHE/$NAME.tar.bz2"
if [ ! -d "$CACHE/$NAME" ]; then
  if [ ! -f "$ARCHIVE" ] || [ "$(sha256_of "$ARCHIVE")" != "$SHA256" ]; then
    curl --fail --location --retry 2 --silent --show-error "$URL" -o "$ARCHIVE.partial"
    mv "$ARCHIVE.partial" "$ARCHIVE"
  fi
  actual=$(sha256_of "$ARCHIVE")
  if [ "$actual" != "$SHA256" ]; then
    echo "checksum mismatch for $NAME.tar.bz2: expected $SHA256, got $actual" >&2
    rm -f "$ARCHIVE"
    exit 1
  fi
  rm -rf "$CACHE/extracting"
  mkdir -p "$CACHE/extracting"
  (cd "$CACHE/extracting" && tar -xjf "../$NAME.tar.bz2")
  mv "$CACHE/extracting/$NAME" "$CACHE/$NAME"
  rmdir "$CACHE/extracting"
fi
if command -v cygpath >/dev/null 2>&1; then cygpath -m "$CACHE/$NAME"; else echo "$CACHE/$NAME"; fi
