#!/bin/sh
# Installs the pinned LunarG Vulkan SDK (headers, import library and glslc, needed only to build whisper.cpp)
# on a Windows CI runner and exports VULKAN_SDK. The installer is checked against its SHA-256 first.
# The SDK is a build tool only; the app never bundles it (vulkan-1.dll comes with the GPU driver).
set -eu
VERSION="1.4.321.1"
SHA256="baaa4f7ca11ed3d82aa1c102b21208915485bbaa473068c763daa425cca468bd"
URL="https://sdk.lunarg.com/sdk/download/$VERSION/windows/vulkansdk-windows-X64-$VERSION.exe"
INSTALLER="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/vulkansdk-$VERSION.exe"
curl --fail --location --retry 3 --silent --show-error "$URL" --output "$INSTALLER"
actual=$(sha256sum "$INSTALLER" | cut -d' ' -f1 | tr -d '\\')
if [ "$actual" != "$SHA256" ]; then
  echo "checksum mismatch for the Vulkan SDK installer: expected $SHA256, got $actual" >&2
  exit 1
fi
"$INSTALLER" --accept-licenses --default-answer --confirm-command install
SDK_DIR="C:\\VulkanSDK\\$VERSION"
SDK_UNIX=$(cygpath -u "$SDK_DIR")
test -f "$SDK_UNIX/Lib/vulkan-1.lib"
test -f "$SDK_UNIX/Bin/glslc.exe"
if [ -n "${GITHUB_ENV:-}" ]; then
  echo "VULKAN_SDK=$SDK_DIR" >> "$GITHUB_ENV"
fi
echo "Vulkan SDK $VERSION installed in $SDK_DIR"
