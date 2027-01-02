#!/bin/bash
# Builds "printshop.app" into a folder, for both kinds of Mac: ./build.sh <folder> [version]
# With ONE=1 it's only for this kind, which is quicker to try things with.
# A test copy's projects folder is a made-up one: PROJECTS.
# With TEST=1 it's "printshop test.app", with names, a port and a folder of its own, beside a printshop that's in use.
# It needs Rust with both of its Mac targets, Xcode 26 or later, and the built page (PAGE, by default ../app).
set -euo pipefail
cd "$(dirname "$0")"
OUT="${1:?a folder to build into}"; VERSION="${2:-0}"
PAGE="${PAGE:-../app}"
[ -f "$PAGE/dist/index.html" ] || { echo "There's no built page in $PAGE." >&2; exit 1; }
NAME=printshop; [ "${TEST:-0}" = 0 ] || NAME="printshop test"
APP="$OUT/$NAME.app"; PROGRAMS="$APP/Contents/MacOS"; RESOURCES="$APP/Contents/Resources"
rm -rf "$APP"; mkdir -p "$PROGRAMS" "$RESOURCES/page" "$APP/Contents/Library/LaunchAgents"

export MACOSX_DEPLOYMENT_TARGET=13.0 PATH="$HOME/.cargo/bin:$PATH"
KINDS=(arm64 x86_64); [ "${ONE:-0}" = 0 ] || KINDS=("$(uname -m)")
PARTS="$(mktemp -d)"; trap 'rm -rf "$PARTS"' EXIT
TARGETS=(); for kind in "${KINDS[@]}"; do TARGETS+=(--target "${kind/arm64/aarch64}-apple-darwin"); done
cargo build --release --locked --manifest-path ../server/Cargo.toml "${TARGETS[@]}"
swift_program() { # swift_program <name> <files...>: for each kind at once
  local name="$1" kind work=(); shift
  for kind in "${KINDS[@]}"; do
    swiftc -O -parse-as-library -target "$kind-apple-macos$MACOSX_DEPLOYMENT_TARGET" "$@" -o "$PARTS/$name-$kind" & work+=($!)
  done
  for kind in "${work[@]}"; do wait "$kind"; done
}
swift_program printshop-app OpenRules.swift Open.swift Install.swift UpdateRules.swift Update.swift Views.swift App.swift
swift_program printshop-agent Agent.swift
swift_program printshop-read Read.swift
for kind in "${KINDS[@]}"; do
  cp "${CARGO_TARGET_DIR:-../server/target}/${kind/arm64/aarch64}-apple-darwin/release/printshop" "$PARTS/printshop-server-$kind"
done
for name in printshop-app printshop-agent printshop-read printshop-server; do
  lipo -create "${KINDS[@]/#/$PARTS/$name-}" -output "$PROGRAMS/$name"
done
cp -R "$PAGE/static" "$PAGE/dist" "$RESOURCES/page/"

PLIST="$APP/Contents/Info.plist"; cp Info.plist "$PLIST"
plutil -replace CFBundleShortVersionString -string "$VERSION" "$PLIST"
ID=local.printshop
if [ "$NAME" != printshop ]; then
  ID=local.printshop-test
  plutil -replace CFBundleIdentifier -string "$ID" "$PLIST"
  plutil -replace CFBundleName -string "$NAME" "$PLIST"
  plutil -insert PrintshopHost -string printshop-apptest "$PLIST"
  plutil -insert PrintshopPort -string 8791 "$PLIST"
  plutil -insert PrintshopReleases -string http://127.0.0.1:8792/releases "$PLIST" # made up, as is this
  plutil -insert PrintshopReleasesAPI -string http://127.0.0.1:8792 "$PLIST"
  plutil -insert PrintshopProjects -string "${PROJECTS:-/private/tmp/printshop-test-projects}" "$PLIST"
  plutil -remove CFBundleURLTypes "$PLIST" # links stay with the one that's in use
fi
cat > "$APP/Contents/Library/LaunchAgents/$ID.agent.plist" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>Label</key><string>$ID.agent</string>
  <key>BundleProgram</key><string>Contents/MacOS/printshop-agent</string>
  <key>AssociatedBundleIdentifiers</key><string>$ID</string>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
</dict></plist>
P

xcrun --find actool >/dev/null 2>&1 || export DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer
xcrun actool Icon.icon --compile "$RESOURCES" --app-icon Icon --platform macosx \
  --minimum-deployment-target 13.0 --output-partial-info-plist "$OUT/icon.plist" >"$OUT/actool.log" ||
  { cat "$OUT/actool.log"; exit 1; }
rm "$OUT/icon.plist" "$OUT/actool.log"
for program in printshop-server printshop-read printshop-agent; do codesign --force --sign - "$PROGRAMS/$program"; done
codesign --force --sign - "$APP"
echo "built $APP"
