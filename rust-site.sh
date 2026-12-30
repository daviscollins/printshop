#!/bin/bash
# For working on the new server, on a Mac: runs it at https://printshop-rust.local, beside printshop-dev.local, and on
# this computer at http://localhost:8094. It has a made-up household and made-up printers, and can't reach the internet,
# a real printer or an installation's data. Safe to run again: each run rebuilds the page and the server.
#   ./rust-site.sh           sets it up, or brings it up to date
#   ./rust-site.sh reset     the same, with the household as new
#   ./rust-site.sh remove    takes all of it away again
set -euo pipefail
export PATH="/opt/homebrew/bin:/usr/local/bin:$HOME/.orbstack/bin:$PATH"
DIR="$(cd "$(dirname "$0")" && pwd)"; cd "$DIR"
CADDYFILE="${CADDYFILE:-/opt/homebrew/etc/Caddyfile}"
[[ "$DIR" != *[[:space:]\"]* ]] || { echo "This folder's path has a space or a quote in it, which Caddy can't take here."; exit 1; }
MODE="${1:-keep}"
case "$MODE" in keep|reset|remove) ;; *) echo "Use: ./rust-site.sh [reset|remove]"; exit 1 ;; esac

# The folder this git worktree belongs to, which stays put
LIVE="$(cd "$(git rev-parse --git-common-dir)/.." && pwd)"
CERTS="$LIVE/https/printshop-rust"
L=local.printshop-rust-bonjour; P="$HOME/Library/LaunchAgents/$L.plist"
export PUID="$(id -u)" PGID="$(id -g)" TZ="${TZ:-$(readlink /etc/localtime | sed 's|.*zoneinfo/||')}"
compose() { docker compose -f compare/site/compose.yaml "$@"; }
# The Caddyfile is only replaced by one that Caddy accepts
use_caddyfile() { # use_caddyfile <new file> <what to say>
  local backup; backup="$CADDYFILE.bak-printshop-$(date +%Y%m%d-%H%M%S)"
  caddy validate --config "$1" --adapter caddyfile >/dev/null 2>&1 || { echo "Caddy rejected the change, so your Caddyfile is as it was"; return 1; }
  cp -p "$CADDYFILE" "$backup"; cat "$1" > "$CADDYFILE"
  if caddy reload --config "$CADDYFILE" --adapter caddyfile >/dev/null 2>&1; then echo "Caddy: $2 (backup: $backup)"
  else cat "$backup" > "$CADDYFILE"; echo "Caddy didn't take the change, so your Caddyfile was put back"; return 1; fi
}
NEW="$(mktemp)"; trap 'rm -f "$NEW"' EXIT

if [ "$MODE" = remove ]; then
  compose down --rmi local
  launchctl bootout "gui/$(id -u)/$L" 2>/dev/null || true
  rm -f "$P"
  if grep -qxF '# printshop-rust begin' "$CADDYFILE" && grep -qxF '# printshop-rust end' "$CADDYFILE"; then
    sed '/^# printshop-rust begin$/,/^# printshop-rust end$/d' "$CADDYFILE" > "$NEW"
    use_caddyfile "$NEW" removed
  fi
  rm -rf rust-site "$CERTS"
  echo "printshop-rust.local is gone"; exit
fi

[ -d web/node_modules ] || (cd web && npm ci --silent)
(cd web && npx vite build --logLevel warn)
compose build --quiet
[ "$MODE" != reset ] || compose down
mkdir -p rust-site
docker run --rm --network none --user "$PUID:$PGID" -e "TZ=$TZ" -v "$DIR:/src:ro" -v "$DIR/rust-site:/site" \
  printshop-rust-printers:local python -B /src/compare/site/household.py /site "$MODE"   # it also takes the old one away: seen from here that can lag
compose up -d --quiet-pull 2>&1 | grep -i error || true
for _ in $(seq 30); do
  ! curl -sf -m 2 http://127.0.0.1:8094/api/ping >/dev/null || { UP=1; break; }
  sleep 1
done
[ -n "${UP:-}" ] || { echo "It didn't start. Last log lines:"; compose logs --tail 20; exit 1; }

# https is what lets the 3D view run on other devices. The certificate stays with the live folder.
"$LIVE/https.sh" printshop-rust.local
if ! grep -qxF '# printshop-rust begin' "$CADDYFILE"; then
  cp "$CADDYFILE" "$NEW"
  # http only hands out the certificate, which devices fetch before they trust it. The rest goes to https.
  cat >> "$NEW" <<CADDY

# printshop-rust begin
http://printshop-rust.local {
	@outside not remote_ip private_ranges
	abort @outside
	handle /ca.crt {
		root * $CERTS/public
		header Content-Type application/x-x509-ca-cert
		file_server
	}
	handle {
		redir https://printshop-rust.local{uri}
	}
}

https://printshop-rust.local {
	tls "$CERTS/site.crt" "$CERTS/site.key"
	@outside not remote_ip private_ranges
	abort @outside
	reverse_proxy 127.0.0.1:8094
}
# printshop-rust end
CADDY
  use_caddyfile "$NEW" added
fi

if [ ! -f "$P" ]; then
  SCRIPT="$LIVE/bonjour.sh"; grep -q 'NAME=' "$SCRIPT" || SCRIPT="$DIR/bonjour.sh"
  cat > "$P" <<PL
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>Label</key><string>$L</string>
  <key>ProgramArguments</key><array><string>/bin/bash</string><string>$SCRIPT</string><string>printshop-rust</string></array>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
</dict></plist>
PL
  launchctl bootstrap "gui/$(id -u)" "$P"
fi
echo "New server: https://printshop-rust.local (each device trusts http://printshop-rust.local/ca.crt once)"
