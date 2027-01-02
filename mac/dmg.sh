#!/bin/bash
# Builds the disk image the app is downloaded as, and its sum, into a folder: ./dmg.sh <folder> [version]
# APP is one that's built already, when only the window changes.
# What build.sh reads (TEST, PROJECTS, PAGE) counts here too.
set -euo pipefail
cd "$(dirname "$0")"
OUT="${1:?a folder to build into}"; mkdir -p "$OUT"; OUT="$(cd "$OUT" && pwd)"
NAME=printshop; [ "${TEST:-0}" = 0 ] || NAME="printshop test"
IMAGE="$OUT/${NAME// /-}.dmg"
STAGE="$(mktemp -d /private/tmp/printshop-disk.XXXXXX)"; trap 'rm -rf "$STAGE"' EXIT
[ -n "${APP:-}" ] || { ./build.sh "$STAGE/built" "${2:-0}"; APP="$STAGE/built/$NAME.app"; }
mkdir "$STAGE/disk"
ditto "$APP" "$STAGE/disk/$NAME.app"
ln -s /Applications "$STAGE/disk/Applications" # to drag it onto
# the window's picture, in both sizes
mkdir "$STAGE/disk/.background"
swift disk/render.swift disk/background.svg "$STAGE"
tiffutil -cathidpicheck "$STAGE/background.png" "$STAGE/background@2x.png" -out "$STAGE/disk/.background/background.tiff" >/dev/null

# How the window looks is in a file that Finder wrote once. LAYOUT=1 has it write a new one, after a change to the numbers
# below. It may ask whether this may control it.
LOOK="disk/${NAME// /-}.DS_Store"
if [ "${LAYOUT:-0}" = 1 ]; then
  [ ! -e "/Volumes/$NAME" ] || { echo "Eject the disk named $NAME first." >&2; exit 1; }
  hdiutil create -quiet -ov -volname "$NAME" -srcfolder "$STAGE/disk" -fs HFS+ -format UDRW "$STAGE/draft.dmg"
  hdiutil attach -quiet -noautoopen "$STAGE/draft.dmg"
  trap 'hdiutil detach -quiet "/Volumes/$NAME" 2>/dev/null || true; rm -rf "$STAGE"' EXIT
osascript - "$NAME" <<'SCRIPT'
on run arguments
    set theName to item 1 of arguments
    tell application "Finder"
        tell disk theName
            open
            set current view of container window to icon view
            set toolbar visible of container window to false
            set statusbar visible of container window to false
            set bounds of container window to {200, 120, 860, 568}
            set look to icon view options of container window
            set arrangement of look to not arranged
            set icon size of look to 128
            set text size of look to 13
            set background picture of look to file ".background:background.tiff"
            set position of item (theName & ".app") to {165, 215}
            set position of item "Applications" to {495, 215}
            close
            open
            delay 2
            close
        end tell
    end tell
end run
SCRIPT
  hdiutil detach -quiet "/Volumes/$NAME" # Finder writes the file only now
  hdiutil attach -quiet -noautoopen -nobrowse -readonly "$STAGE/draft.dmg"
  cp "/Volumes/$NAME/.DS_Store" "$LOOK"; chmod 644 "$LOOK"
  hdiutil detach -quiet "/Volumes/$NAME"
fi
cp "$LOOK" "$STAGE/disk/.DS_Store"
hdiutil create -quiet -ov -volname "$NAME" -srcfolder "$STAGE/disk" -fs HFS+ -format UDZO "$IMAGE"
(cd "$OUT" && shasum -a 256 "$(basename "$IMAGE")" > "$(basename "$IMAGE").sha256")
echo "built $IMAGE"
