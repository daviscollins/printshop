#!/bin/bash
# Checks the helper on this Mac: its rules, then an install, a repair and an uninstall of a fresh build, comparing what
# has printshop's name before and after. It stops if the helper is already installed here.
set -euo pipefail
cd "$(dirname "$0")"
APPS=/Applications; [ -w "$APPS" ] || APPS="$HOME/Applications" # as install.sh picks it
APP="$APPS/printshop Helper.app"
[ ! -e "$APP" ] || { echo "The helper is installed here. Uninstall it first."; exit 1; }
TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT

swiftc -parse-as-library Rules.swift checks.swift -o "$TMP/checks" && "$TMP/checks"
./build.sh "$TMP" 2> "$TMP/build.log" || { cat "$TMP/build.log"; exit 1; }
[ "$(lipo -archs "$TMP/printshop Helper.app/Contents/MacOS/printshop-helper")" = "x86_64 arm64" ]
ditto -c -k --keepParent "$TMP/printshop Helper.app" "$TMP/app.zip"
SUM="$(shasum -a 256 "$TMP/app.zip" | cut -d' ' -f1)"
sed -e "s|__URL__|file://$TMP/app.zip|" -e "s|__SUM__|$SUM|" install.sh > "$TMP/install.sh"
echo "✓ builds for both kinds of Mac"

FOLDER="$TMP/3D \"Prints\" & more"; mkdir -p "$FOLDER"; echo model > "$FOLDER/a.3mf"
traces() { { find "$HOME/Library" "$APPS" -maxdepth 3 -iname '*printshop*helper*' 2>/dev/null || true; } | sort; } # some of the Library can't be looked into
traces > "$TMP/before"
run() { bash "$TMP/install.sh" "$@" --yes --no-open > "$TMP/run.log" 2>&1 || { cat "$TMP/run.log"; exit 1; }; }
run "http://printshop.local/" --folder "$FOLDER"
codesign --verify --strict "$APP"
[ "$(plutil -extract folder raw -o - "$APP/Contents/Resources/config.plist")" = "$(cd "$FOLDER" && pwd)" ]
[ "$(plutil -extract address raw -o - "$APP/Contents/Resources/config.plist")" = "http://printshop.local" ]
echo "✓ installs"
run # a repair, which keeps what it was told
[ "$(plutil -extract address raw -o - "$APP/Contents/Resources/config.plist")" = "http://printshop.local" ]
echo "✓ repairs"
sed "s|^APP_SUM=.*|APP_SUM=0|" "$TMP/install.sh" > "$TMP/bad.sh"
! bash "$TMP/bad.sh" --yes --no-open > "$TMP/run.log" 2>&1
codesign --verify --strict "$APP"
echo "✓ a wrong download changes nothing"
run uninstall
[ ! -e "$APP" ]
diff "$TMP/before" <(traces)
[ "$(cat "$FOLDER/a.3mf")" = model ]
[ -z "$(find "$APPS" -maxdepth 1 -name '.printshop-helper.*')" ]
echo "✓ uninstalls, leaving nothing with its name and the projects folder as it was"
