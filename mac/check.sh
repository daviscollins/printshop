#!/bin/bash
# Checks the Mac app: its rules, the server's tests on a Mac, then that it builds as a whole app for both kinds of Mac. Needs what build.sh needs.
# What needs a click, such as setting it up, is tried by hand with a TEST=1 copy.
set -euo pipefail
cd "$(dirname "$0")"
TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
swiftc -parse-as-library OpenRules.swift checks/opening.swift -o "$TMP/opening" & one=$!
swiftc -parse-as-library UpdateRules.swift checks/updating.swift -o "$TMP/updating" & two=$!
wait "$one"; wait "$two"
"$TMP/opening"; "$TMP/updating"
PATH="$HOME/.cargo/bin:$PATH" cargo test --quiet --locked --workspace --manifest-path ../server/Cargo.toml > "$TMP/server.log" 2>&1 || { cat "$TMP/server.log"; exit 1; }
echo "✓ the server's tests on a Mac"
if [ ! -f "${PAGE:-../app}/dist/index.html" ]; then # the app itself is built without the page's checks here
  mkdir -p "$TMP/page/dist"; cp -R ../app/static "$TMP/page/"; echo '<!doctype html>' > "$TMP/page/dist/index.html"
  printf '{"version":"","release":false}' > "$TMP/page/dist/version.json"; export PAGE="$TMP/page"
fi
TEST=1 ./build.sh "$TMP/out" 0 > "$TMP/build.log" 2>&1 || { cat "$TMP/build.log"; exit 1; }
APP="$TMP/out/printshop test.app"
codesign --verify --deep --strict "$APP"
for program in "$APP"/Contents/MacOS/*; do
  [ "$(lipo -archs "$program" | tr ' ' '\n' | sort | xargs)" = "arm64 x86_64" ] || { echo "$program isn't for both kinds of Mac"; exit 1; }
done
echo "✓ builds for both kinds of Mac"
