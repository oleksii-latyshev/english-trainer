#!/bin/sh
# Copies the app-local Visual C++ runtime (x64 Microsoft.VC*.CRT) next to the helpers in $1 so a clean
# Windows PC does not need the Visual C++ Redistributable installed. Run in a Visual Studio developer
# environment (vcvars sets VCToolsRedistDir).
set -eu
[ $# -eq 1 ] || { echo "usage: copy-vc-runtime.sh <destination>" >&2; exit 2; }
DEST="$1"
[ -n "${VCToolsRedistDir:-}" ] || { echo "VCToolsRedistDir is not set; run in a Visual Studio developer environment" >&2; exit 1; }
REDIST=$(cygpath -u "$VCToolsRedistDir")
CRT=""
for candidate in "${REDIST%/}"/x64/Microsoft.VC*.CRT; do
  [ -d "$candidate" ] && CRT="$candidate"
done
[ -n "$CRT" ] || { echo "no x64 Microsoft.VC*.CRT folder under $VCToolsRedistDir" >&2; exit 1; }
mkdir -p "$DEST"
copied=0
for dll in "$CRT"/msvcp140*.dll "$CRT"/vcruntime140*.dll "$CRT"/concrt140.dll; do
  [ -f "$dll" ] || continue
  cp "$dll" "$DEST/"
  copied=$((copied + 1))
done
for openmp in "${REDIST%/}"/x64/Microsoft.VC*.OpenMP/vcomp140.dll; do
  [ -f "$openmp" ] || continue
  cp "$openmp" "$DEST/"
  copied=$((copied + 1))
done
for required in msvcp140.dll vcruntime140.dll vcruntime140_1.dll; do
  [ -f "$DEST/$required" ] || { echo "$required was not copied from $CRT" >&2; exit 1; }
done
echo "copied $copied Visual C++ runtime DLLs from $CRT to $DEST"
