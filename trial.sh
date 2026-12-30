#!/bin/bash
# For working on the new server, on a Mac: the owner's printshop gets the Rust server for a few days, and the Python one
# runs beside it at http://printshop-python.local, on the same printers, to see whether both show and record the same.
# The Python one has a copy of the data, without the Bambu account and the sign-ins, and can't change the projects.
#   ./trial.sh start      only switches if the printers take a second connection, and goes back by itself if the Rust
#                         server doesn't get going
#   ./trial.sh compare    says where the two differ so far
#   ./trial.sh stop       gives the Python server back, with everything that was changed in the meantime
#   ./trial.sh undo       the same, but with the data as it was before the trial. What changed since is set aside
set -euo pipefail
export PATH="/opt/homebrew/bin:/usr/local/bin:$HOME/.orbstack/bin:$PATH"
DIR="$(cd "$(dirname "$0")" && pwd)"; cd "$DIR"
MODE="${1:-}"
case "$MODE" in start|compare|stop|undo) ;; *) echo "Use: ./trial.sh start|compare|stop|undo"; exit 1 ;; esac

# The owner's installation: the folder this git worktree belongs to. The TRIAL_ settings are only for compare/trial/test.sh
OWNER="${TRIAL_OWNER:-$(cd "$(git rev-parse --git-common-dir)/.." && pwd)}"
CADDYFILE="${CADDYFILE:-/opt/homebrew/etc/Caddyfile}"
RUST=printshop-trial:local
BEFORE="$OWNER/updates/before-trial"   # git leaves updates/ alone
ZONE="${TZ:-$(readlink /etc/localtime | sed 's|.*zoneinfo/||')}"
L=local.printshop-python-bonjour; P="$HOME/Library/LaunchAgents/$L.plist"

# The owner's own, which goes by its own .env and nothing that's set here
owners() { (cd "$OWNER" && env -u PUID -u PGID -u TZ -u PRINTS_ON -u PRINTS_DIR -u PUBLIC_HOST -u LOCAL_HTTPS -u DEMO_URL -u INSTALL_DIR -u UPDATES -u COMPOSE_FILE docker compose "$@"); }
use_rust() { owners -f compose.yaml -f "$DIR/compare/trial/instance.yaml" up -d --no-deps --no-build printshop > /dev/null 2>&1; }
use_python() { owners -f compose.yaml up -d --no-deps --no-build printshop > /dev/null 2>&1; }
has_rust() { [ "$(docker inspect printshop --format '{{.Config.Image}}' 2>/dev/null)" = "$RUST" ]; }
answers() { # answers <port>
  for _ in $(seq 60); do ! curl -sf -m 2 "http://127.0.0.1:$1/api/ping" > /dev/null || return 0; sleep 0.5; done
  return 1
}
# The one beside it
beside() {
  local prints=0 folder="$DIR/trial/no-prints" set
  set="$(sed -n 's/^PRINTS_DIR="\(.*\)"$/\1/p' "$OWNER/.env" 2>/dev/null || true)"
  if [ -d "$set" ] && grep -qx 'PRINTS_ON=1' "$OWNER/.env"; then prints=1; folder="$set"; fi
  PUID="$(id -u)" PGID="$(id -g)" TZ="$ZONE" OWNER="$OWNER" PRINTS_ON="$prints" PRINTS_DIR="$folder" PRINTERS="${PRINTERS:-}" \
    docker compose -f compare/trial/compose.yaml ${TRIAL_ALSO:+-f "$TRIAL_ALSO"} "$@"
}
# What only reads files can't reach anything
look() { docker run --rm --network none --user "$(id -u):$(id -g)" -e "TZ=$ZONE" -v "$DIR/compare:/compare:ro" "$@"; }

# ── its address ──

use_caddyfile() { # use_caddyfile <new file>    only one that Caddy accepts
  local backup; backup="$CADDYFILE.bak-printshop-$(date +%Y%m%d-%H%M%S)"
  caddy validate --config "$1" --adapter caddyfile > /dev/null 2>&1 || { echo "Caddy rejected the change, so your Caddyfile is as it was"; return 1; }
  cp -p "$CADDYFILE" "$backup"; cat "$1" > "$CADDYFILE"
  caddy reload --config "$CADDYFILE" --adapter caddyfile > /dev/null 2>&1 || { cat "$backup" > "$CADDYFILE"; echo "Caddy didn't take the change, so your Caddyfile was put back"; return 1; }
}
address_block() {
  cat <<'CADDY'

# printshop-python begin
http://printshop-python.local {
	@outside not remote_ip private_ranges
	abort @outside
	reverse_proxy 127.0.0.1:8093
}
# printshop-python end
CADDY
}
add_address() {
  [ -f "$CADDYFILE" ] || return 0
  local new; new="$(mktemp)"
  if ! grep -qxF '# printshop-python begin' "$CADDYFILE"; then
    { cat "$CADDYFILE"; address_block; } > "$new"
    use_caddyfile "$new" || { rm -f "$new"; return 1; }
  fi
  rm -f "$new"
  cat > "$P" <<PL
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>Label</key><string>$L</string>
  <key>ProgramArguments</key><array><string>/bin/bash</string><string>$DIR/bonjour.sh</string><string>printshop-python</string></array>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
</dict></plist>
PL
  launchctl bootout "gui/$(id -u)/$L" 2>/dev/null || true
  launchctl bootstrap "gui/$(id -u)" "$P"
}
remove_address() {
  [ -f "$CADDYFILE" ] || return 0
  launchctl bootout "gui/$(id -u)/$L" 2>/dev/null || true
  rm -f "$P"
  if grep -qxF '# printshop-python begin' "$CADDYFILE" && grep -qxF '# printshop-python end' "$CADDYFILE"; then
    local new; new="$(mktemp)"
    sed '/^# printshop-python begin$/,/^# printshop-python end$/d' "$CADDYFILE" > "$new"
    use_caddyfile "$new" || true; rm -f "$new"
  fi
}

# ── going back ──

take_away() { # everything but the owner's printshop, and the copy from before
  remove_address
  beside down > /dev/null 2>&1 || true
  ! has_rust && docker image rm "$RUST" > /dev/null 2>&1 || true
  rm -rf trial
}
go_back() {
  has_rust || return 0
  use_python && answers 8098 || { echo "The Python server doesn't start. Nothing was taken away. See: docker logs printshop"; exit 1; }
}

if [ "$MODE" = stop ]; then
  go_back; take_away
  echo "Your printshop has the Python server again, with everything that was changed in the meantime"
  [ ! -d "$BEFORE" ] || echo "The data from before the trial is still in $BEFORE"
  exit
fi

if [ "$MODE" = undo ]; then
  [ -d "$BEFORE" ] || { echo "There's no copy from before a trial"; exit 1; }
  ASIDE="$OWNER/updates/during-trial-$(date +%Y%m%d-%H%M%S)"
  docker stop printshop > /dev/null
  mv "$OWNER/data" "$ASIDE"; cp -Rp "$BEFORE" "$OWNER/data"
  use_python; docker start printshop > /dev/null
  answers 8098 || { echo "The Python server doesn't start. See: docker logs printshop"; exit 1; }
  take_away
  echo "Your printshop has the Python server again, with the data from before the trial"
  echo "What was changed during it is in $ASIDE"; exit
fi

if [ "$MODE" = compare ]; then
  [ -f trial/started ] || { echo "There's no trial. Start one with ./trial.sh start"; exit 1; }
  has_rust || echo "✗ Your printshop doesn't have the Rust server any more: something else started it since"
  # The owner's, as they are now. The comparison only gets to see copies
  NOW="$DIR/trial/rust"; rm -rf "$NOW"; mkdir "$NOW"; trap 'rm -rf "$NOW"' EXIT
  for name in library prints; do [ ! -f "$OWNER/data/$name.json" ] || cp "$OWNER/data/$name.json" "$NOW/"; done
  look -v "$DIR/trial:/trial:ro" printshop:local python -B /compare/trial.py compare /trial
  exit
fi

# ── starting ──

[ ! -e trial ] || { echo "There's a trial already. Stop it first for a new one."; exit 1; }
[ ! -e "$BEFORE" ] || { echo "The data from before an earlier trial is still in $BEFORE. Move it away first."; exit 1; }
[ -f "$OWNER/data/printer.json" ] || { echo "No printer is set up in $OWNER"; exit 1; }
answers 8098 || { echo "Your printshop doesn't answer"; exit 1; }
mkdir -p "$OWNER/updates" && [ -w "$OWNER/updates" ] || { echo "Nothing can be saved in $OWNER/updates"; exit 1; }
[ -n "${TRIAL_IS_BUILT:-}" ] || docker build -q -t "$RUST" server > /dev/null

# From here on, whatever goes wrong ends with the Python server and nothing left behind
SWITCHED=""
give_up() {
  trap - EXIT INT TERM
  echo "$1"
  if [ -n "$SWITCHED" ]; then use_python || true; docker start printshop > /dev/null 2>&1 || true; answers 8098 || echo "The Python server doesn't start either. See: docker logs printshop"; fi
  if [ -d "$BEFORE" ]; then mv "$BEFORE" "$BEFORE-$(date +%Y%m%d-%H%M%S)"; fi
  take_away
  echo "There's no trial now. Your printshop has the Python server."; exit 1
}
trap 'give_up "It was stopped."' EXIT INT TERM

# It has the printers' access codes in it, so only this user can read it
(umask 077; mkdir -p trial/data trial/watched trial/no-prints)
# Never bambu.json, auth.json or invite.json: the Bambu account and the sign-ins
for name in printer library settings care history prints favorites models saves ideas; do
  [ ! -f "$OWNER/data/$name.json" ] || cp -p "$OWNER/data/$name.json" trial/data/
done
for name in thumbs photos saves; do [ ! -d "$OWNER/data/$name" ] || cp -Rp "$OWNER/data/$name" trial/data/; done
PRINTERS="$(look -v "$DIR/trial/data:/data:ro" printshop:local python -B /compare/trial.py addresses /data)" || give_up "No printer has a home address."
beside up -d --quiet-pull net python > /dev/null 2>&1 || give_up "The Python server on a copy doesn't start."
answers 8093 || give_up "The Python server on a copy doesn't answer."
WAIT="${TRIAL_WAIT:-120}"
connects() { beside run --rm --no-deps -T watcher python -B /compare/trial.py connects "$WAIT" "$1" 2> /dev/null; }
echo "Your printshop is as it was. Seeing for $WAIT seconds whether the printers take a second connection"
connects rust || give_up "So your printshop wasn't switched."

echo "Switching your printshop to the Rust server"
SWITCHED=1
docker stop printshop > /dev/null
(umask 077; cp -Rp "$OWNER/data" "$BEFORE") || give_up "The data couldn't be copied."
chmod 700 "$BEFORE"
use_rust && answers 8098 || give_up "The Rust server doesn't start."
connects python || give_up "So your printshop was switched back."
date +%s > trial/started
beside up -d --no-deps watcher > /dev/null 2>&1 || give_up "What compares the two doesn't start."
add_address || give_up "The address couldn't be added."
trap - EXIT INT TERM
echo "The trial is running. Your printshop has the Rust server, and the Python one is at http://printshop-python.local"
