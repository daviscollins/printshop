#!/bin/bash
# For working on printshop, on a Mac: serves the demo built from this folder at https://printshop-dev.local, and on
# this computer at http://localhost:8095. Made-up data and no server. Safe to run again:
# each run rebuilds the demo.
set -euo pipefail
export PATH="/opt/homebrew/bin:/usr/local/bin:$PATH"
DIR="$(cd "$(dirname "$0")" && pwd)"; cd "$DIR"
CADDYFILE="${CADDYFILE:-/opt/homebrew/etc/Caddyfile}"
[[ "$DIR" != *[[:space:]\"]* ]] || { echo "This folder's path has a space or a quote in it, which Caddy can't take here."; exit 1; }

[ -d web/node_modules ] || (cd web && npm ci --silent)
(cd web && npm run build:demo --silent -- --logLevel warn)

# The folder this git worktree belongs to, which stays put
LIVE="$(cd "$(git rev-parse --git-common-dir)/.." && pwd)"
# https is what lets the 3D view run on other devices. The certificate stays with the live folder.
"$LIVE/https.sh" printshop-dev.local
CERTS="$LIVE/https/printshop-dev"

if ! grep -qF '# printshop-dev begin' "$CADDYFILE"; then
  BK="$CADDYFILE.bak-printshop-$(date +%Y%m%d-%H%M%S)"; cp "$CADDYFILE" "$BK"
  HOME_ONLY="\t@outside not remote_ip private_ranges\n\tabort @outside\n"
  FILES="\troot * $DIR/web/dist-demo\n\ttry_files {path} /index.html\n\tfile_server\n"
  # http only hands out the certificate, which devices fetch before they trust it. The rest goes to https, since
  # over http the 3D view is silently missing.
  CERT="\thandle /ca.crt {\n\t\troot * $CERTS/public\n\t\theader Content-Type application/x-x509-ca-cert\n\t\tfile_server\n\t}\n"
  {
    printf '%b' "\n# printshop-dev begin\nhttp://printshop-dev.local {\n$HOME_ONLY$CERT\thandle {\n\t\tredir https://printshop-dev.local{uri}\n\t}\n}\n"
    printf '%b' "\nhttps://printshop-dev.local {\n\ttls \"$CERTS/site.crt\" \"$CERTS/site.key\"\n$HOME_ONLY$FILES}\n"
    printf '%b' "\nhttp://localhost:8095 {\n\tbind 127.0.0.1\n$FILES}\n# printshop-dev end\n"
  } >> "$CADDYFILE"
  if caddy validate --config "$CADDYFILE" --adapter caddyfile >/dev/null 2>&1 && caddy reload --config "$CADDYFILE" --adapter caddyfile >/dev/null 2>&1; then
    echo "Caddy: added (backup: $BK)"
  else
    cp "$BK" "$CADDYFILE"; echo "Caddy rejected the change, so your Caddyfile was put back"; exit 1
  fi
fi

L=local.printshop-dev-bonjour; P="$HOME/Library/LaunchAgents/$L.plist"
if [ ! -f "$P" ]; then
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
echo "Dev demo: https://printshop-dev.local (each device trusts http://printshop-dev.local/ca.crt once)"
