#!/bin/bash
# Builds "printshop Helper.app" for both kinds of Mac into a folder: ./build.sh <folder> [version]
set -euo pipefail
cd "$(dirname "$0")"
OUT="${1:?a folder to build into}"; APP="$OUT/printshop Helper.app"
rm -rf "$APP"; mkdir -p "$APP/Contents/MacOS"
for arch in arm64 x86_64; do
  swiftc -O -parse-as-library -target "$arch-apple-macos13.0" Rules.swift App.swift -o "$OUT/helper-$arch"
done
lipo -create "$OUT/helper-arm64" "$OUT/helper-x86_64" -output "$APP/Contents/MacOS/printshop-helper"
rm "$OUT/helper-arm64" "$OUT/helper-x86_64"
cp Info.plist "$APP/Contents/Info.plist"
plutil -replace CFBundleShortVersionString -string "${2:-0}" "$APP/Contents/Info.plist"
codesign --force --sign - "$APP"
