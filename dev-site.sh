#!/bin/bash
# For working on printshop, on a Mac: serves the demo built from this folder at http://printshop-dev.local, and on
# this computer at http://localhost:8095, where the 3D view works too. Made-up data and no server. Safe to run again:
# each run rebuilds the demo.
set -euo pipefail
export PATH="/opt/homebrew/bin:/usr/local/bin:$PATH"
DIR="$(cd "$(dirname "$0")" && pwd)"; cd "$DIR"
CADDYFILE="${CADDYFILE:-/opt/homebrew/etc/Caddyfile}"
[[ "$DIR" != *[[:space:]\"]* ]] || { echo "This folder's path has a space or a quote in it, which Caddy can't take here."; exit 1; }

[ -d web/node_modules ] || (cd web && npm ci --silent)
(cd web && npm run build:demo --silent -- --logLevel warn)

if ! grep -qF 'http://printshop-dev.local' "$CADDYFILE"; then
  BK="$CADDYFILE.bak-printshop-$(date +%Y%m%d-%H%M%S)"; cp "$CADDYFILE" "$BK"
  FILES="\troot * $DIR/web/dist-demo\n\ttry_files {path} /index.html\n\tfile_server\n}\n"
  printf '%b' "\nhttp://printshop-dev.local {\n\t@outside not remote_ip private_ranges\n\tabort @outside\n$FILES\nhttp://localhost:8095 {\n\tbind 127.0.0.1\n$FILES" >> "$CADDYFILE"
  if caddy validate --config "$CADDYFILE" --adapter caddyfile >/dev/null 2>&1 && caddy reload --config "$CADDYFILE" --adapter caddyfile >/dev/null 2>&1; then
    echo "Caddy: added (backup: $BK)"
  else
    cp "$BK" "$CADDYFILE"; echo "Caddy rejected the change, so your Caddyfile was put back"; exit 1
  fi
fi

L=local.printshop-dev-bonjour; P="$HOME/Library/LaunchAgents/$L.plist"
if [ ! -f "$P" ]; then
  # The script of the folder this git worktree belongs to, which stays put
  LIVE="$(cd "$(git rev-parse --git-common-dir)/.." && pwd)"
  SCRIPT="$LIVE/bonjour.sh"; grep -q 'NAME=' "$SCRIPT" || SCRIPT="$DIR/bonjour.sh"
  cat > "$P" <<PL
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>Label</key><string>$L</string>
  <key>ProgramArguments</key><array><string>/bin/bash</string><string>$SCRIPT</string><string>printshop-dev</string></array>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
</dict></plist>
PL
  launchctl bootstrap "gui/$(id -u)" "$P"
fi
echo "Dev demo: http://printshop-dev.local"
