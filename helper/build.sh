#!/bin/bash
# Builds "printshop Helper.app" for both kinds of Mac into a folder: ./build.sh <folder> [version]
set -euo pipefail
cd "$(dirname "$0")"
OUT="${1:?a folder to build into}"; APP="$OUT/printshop Helper.app"
rm -rf "$APP"; mkdir -p "$APP/Contents/MacOS"
for arch in arm64 x86_64; do
  swiftc -O -parse-as-library -target "$arch-apple-macos13.0" Rules.swift App.swift Window.swift -o "$OUT/helper-$arch"
done
lipo -create "$OUT/helper-arm64" "$OUT/helper-x86_64" -output "$APP/Contents/MacOS/printshop-helper"
rm "$OUT/helper-arm64" "$OUT/helper-x86_64"
cp Info.plist "$APP/Contents/Info.plist"
plutil -replace CFBundleShortVersionString -string "${2:-0}" "$APP/Contents/Info.plist"
# The icon, in layers that macOS draws as glass. Only Xcode has the tool for it.
mkdir -p "$APP/Contents/Resources"
xcrun --find actool >/dev/null 2>&1 || export DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer
xcrun actool Icon.icon --compile "$APP/Contents/Resources" --app-icon Icon --platform macosx \
  --minimum-deployment-target 13.0 --output-partial-info-plist "$OUT/icon.plist" >"$OUT/actool.log" ||
  { cat "$OUT/actool.log"; exit 1; }
rm "$OUT/icon.plist" "$OUT/actool.log"
codesign --force --sign - "$APP"
