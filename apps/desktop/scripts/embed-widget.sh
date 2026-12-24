#!/bin/sh
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
source_dir="$root/src-tauri/apple/widget"
app=${1:-"$root/src-tauri/target/release/bundle/macos/English Trainer.app"}
appex="$app/Contents/PlugIns/EvaWidget.appex"
work="$root/src-tauri/target/widget"
version=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$app/Contents/Info.plist")
target=arm64-apple-macos14.0

rm -rf "$work" "$appex"
mkdir -p "$work" "$appex/Contents/MacOS"
sed "s/VERSION/$version/" "$source_dir/Info.plist" > "$appex/Contents/Info.plist"

xcrun swiftc -O -parse-as-library -application-extension -target "$target" \
  -module-name EvaWidget -module-cache-path "$work/cache" \
  -c "$source_dir/EvaWidget.swift" -o "$work/EvaWidget.o"
xcrun swiftc -application-extension -target "$target" \
  -Xlinker -e -Xlinker _NSExtensionMain \
  "$work/EvaWidget.o" -o "$appex/Contents/MacOS/EvaWidget"

codesign --force --sign - --entitlements "$source_dir/Entitlements.plist" "$appex"
codesign --force --sign - --preserve-metadata=entitlements,flags "$app"
codesign --verify --strict "$app"
