#!/bin/bash
# Installs, updates or uninstalls printshop Helper, the app that opens a project's own file in Bambu Studio.
#   curl -fsSL <this file> | bash -s -- <printshop's address>
# Options: --folder <projects folder>, uninstall, --yes (ask nothing), --no-open (leave the browser alone).
set -euo pipefail

APP_URL="__URL__" # both are filled in for each release
APP_SUM="__SUM__"
ID=local.printshop-helper
APPS="$HOME/Applications"
APP="$APPS/printshop Helper.app"
USUAL="$HOME/Library/Mobile Documents/com~apple~CloudDocs/3D Prints"
LSREGISTER=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister

stop() { echo "$*" >&2; exit 1; }
ask() { # ask <question>: the answer is in REPLY. The script itself comes in on stdin, so the keyboard is asked.
  { printf '%s ' "$1" > /dev/tty && IFS= read -r REPLY < /dev/tty; } 2>/dev/null || stop "There's no keyboard to ask. Run this in Terminal."
}
short() { printf '%s' "${1/#$HOME/~}"; }
told() { plutil -extract "$1" raw -o - "$APP/Contents/Resources/config.plist" 2>/dev/null || true; }
browse() { [ "$OPEN" = 0 ] || [ -z "$ADDRESS" ] || open "$ADDRESS/#helper=$1"; }

uninstall() {
  [ -d "$APP" ] || stop "printshop Helper isn't installed for this user."
  echo "Removed: $(short "$APP"), and what macOS remembers about it."
  echo "Kept: your projects folder and everything in it."
  echo "Other browsers and Macs: forget the helper in printshop's Settings, or uninstall it there too."
  if [ "$YES" = 0 ]; then ask "Uninstall? [y/N]"; [[ "$REPLY" == [yY]* ]] || stop "Nothing was changed."; fi
  browse off
  tccutil reset All "$ID" >/dev/null 2>&1 || true
  "$LSREGISTER" -u "$APP" 2>/dev/null || true
  rm -rf "$APP" "$HOME/Library/Saved Application State/$ID.savedState"
  defaults delete "$ID" >/dev/null 2>&1 || true
  echo "printshop Helper is uninstalled."
}

install() {
  case "$(sw_vers -productVersion)" in 1[0-2].*) stop "printshop Helper needs macOS 13 or later." ;; esac
  [ -n "$ADDRESS" ] || stop "Give printshop's address, as in the command on its Settings page."
  ADDRESS="${ADDRESS%/}"
  [[ "$ADDRESS" =~ ^https?://([A-Za-z0-9.-]+|\[[0-9A-Fa-f:]+\])(:[0-9]+)?$ ]] || stop "That isn't an address: $ADDRESS"

  [ -n "$FOLDER" ] || FOLDER="$USUAL"
  while [ ! -d "$FOLDER" ]; do
    [ "$YES" = 0 ] || stop "There's no folder at $(short "$FOLDER")."
    ask "Where is your projects folder? Drag it here, then press Return:"
    # Terminal adds a space, and a backslash before anything unusual, to a folder that's dragged in
    FOLDER="$(printf '%s' "$REPLY" | sed -e 's/[[:space:]]*$//' -e 's/\\\(.\)/\1/g' -e "s/^'\(.*\)'\$/\1/")"
    FOLDER="${FOLDER/#\~/$HOME}"
  done
  FOLDER="$(cd "$FOLDER" && pwd)"

  echo "This adds one app:  $(short "$APP")"
  echo "It opens .3mf files from:  $(short "$FOLDER")"
  echo "Nothing starts by itself, and nothing else on this Mac changes."
  if [ "$YES" = 0 ]; then ask "Continue? [Y/n]"; [[ "$REPLY" != [nN]* ]] || stop "Nothing was changed."; fi

  mkdir -p "$APPS"
  STAGE="$(mktemp -d "$APPS/.printshop-helper.XXXXXX")" # beside its place, so it gets there in one step
  trap 'rm -rf "$STAGE"' EXIT
  curl -fsSL "$APP_URL" -o "$STAGE/app.zip" || stop "The download didn't work. Nothing was changed."
  [ "$(shasum -a 256 "$STAGE/app.zip" | cut -d' ' -f1)" = "$APP_SUM" ] ||
    stop "The download isn't the file printshop published. Nothing was changed."
  ditto -x -k "$STAGE/app.zip" "$STAGE"
  local new="$STAGE/printshop Helper.app"
  mkdir -p "$new/Contents/Resources"
  local config="$new/Contents/Resources/config.plist"
  plutil -create xml1 "$config"
  plutil -insert folder -string "$FOLDER" "$config"
  plutil -insert address -string "$ADDRESS" "$config"
  codesign --force --sign - "$new" 2>/dev/null && codesign --verify --strict "$new" ||
    stop "The app couldn't be signed. Nothing was changed."
  [ ! -d "$APP" ] || mv "$APP" "$STAGE/old.app"
  mv "$new" "$APP" || { [ ! -d "$STAGE/old.app" ] || mv "$STAGE/old.app" "$APP"; stop "Nothing was changed."; }
  "$LSREGISTER" -f "$APP"
  echo "printshop Helper is installed."
  browse on
}

main() {
  ADDRESS="" FOLDER="" YES=0 OPEN=1
  local action=""
  while [ $# -gt 0 ]; do
    case "$1" in
      --folder) [ $# -gt 1 ] || stop "--folder needs a folder."; FOLDER="$2"; shift ;;
      --yes) YES=1 ;;
      --no-open) OPEN=0 ;;
      uninstall) action=uninstall ;;
      -*) stop "Unknown option: $1" ;;
      *) ADDRESS="$1" ;;
    esac
    shift
  done
  [ "$(uname)" = Darwin ] || stop "printshop Helper is for Macs."
  if [ -d "$APP" ]; then
    [ -n "$ADDRESS" ] || ADDRESS="$(told address)"
    if [ -z "$action" ] && [ "$YES" = 0 ]; then
      echo "printshop Helper is already installed."
      ask "Update or repair (u), change the projects folder (f), uninstall (x), or quit (q)?"
      case "$REPLY" in
        u*) ;;
        f*) FOLDER="${FOLDER:-/nowhere}" ;; # so that it's asked for
        x*) action=uninstall ;;
        *) stop "Nothing was changed." ;;
      esac
    fi
    [ -n "$FOLDER" ] || FOLDER="$(told folder)"
  fi
  if [ "$action" = uninstall ]; then uninstall; else install; fi
}

# Nothing runs until the whole script has arrived
main "$@"
