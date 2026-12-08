#!/bin/sh
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
source_dir="$root/src-tauri/apple/widget"
app=${1:-"$root/src-tauri/target/release/bundle/macos/English Trainer.app"}
appex="$app/Contents/PlugIns/EvaWidget.appex"
work="$root/src-tauri/target/widget"
version=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$app/Contents/Info.plist")
xcode=/Applications/Xcode.app/Contents/Developer
target=arm64-apple-macos14.0

rm -rf "$work" "$appex"
mkdir -p "$work" "$appex/Contents/MacOS" "$appex/Contents/Resources"
sed "s/VERSION/$version/" "$source_dir/Info.plist" > "$appex/Contents/Info.plist"

xcrun swiftc -O -parse-as-library -application-extension -target "$target" \
  -module-name EvaWidget -module-cache-path "$work/cache" \
  -emit-const-values-path "$work/EvaWidget.swiftconstvalues" \
  -Xfrontend -const-gather-protocols-file -Xfrontend "$source_dir/app-intents-protocols.json" \
  -c "$source_dir/EvaWidget.swift" -o "$work/EvaWidget.o"
xcrun swiftc -application-extension -target "$target" \
  -Xlinker -e -Xlinker _NSExtensionMain \
  "$work/EvaWidget.o" -o "$appex/Contents/MacOS/EvaWidget"

if [ -d "$xcode" ]; then
  echo "$source_dir/EvaWidget.swift" > "$work/sources.txt"
  echo "$work/EvaWidget.swiftconstvalues" > "$work/consts.txt"
  DEVELOPER_DIR="$xcode" xcrun appintentsmetadataprocessor \
    --output "$appex/Contents/Resources" \
    --toolchain-dir "$xcode/Toolchains/XcodeDefault.xctoolchain" \
    --module-name EvaWidget \
    --sdk-root "$(DEVELOPER_DIR="$xcode" xcrun --show-sdk-path)" \
    --xcode-version "$(DEVELOPER_DIR="$xcode" xcodebuild -version | sed -n 's/Build version //p')" \
    --platform-family macOS --deployment-target 14.0 --target-triple "$target" \
    --source-file-list "$work/sources.txt" --swift-const-vals-list "$work/consts.txt" --force
else
  echo 'Xcode is not installed: the widget is built without its Next button metadata.' >&2
fi

codesign --force --sign - --entitlements "$source_dir/Entitlements.plist" "$appex"
codesign --force --sign - --preserve-metadata=entitlements,flags "$app"
codesign --verify --strict "$app"
