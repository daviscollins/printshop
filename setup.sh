#!/bin/bash
# Installs or updates printshop. Safe to run again; the library in data/ is never touched.
# To open it from anywhere, with a passkey, give it a web address once: PUBLIC_HOST=printshop.example.com ./setup.sh
# For the 3D view without a web address: LOCAL_HTTPS=1 ./setup.sh   Each device then has to trust it once.
# To let the page install updates, or stop it: UPDATES=1 ./setup.sh or UPDATES=0 ./setup.sh
# To link to a demo from the sign-in page, do the same with DEMO_URL=https://demo.example.com
set -euo pipefail
export PATH="/opt/homebrew/bin:/usr/local/bin:$HOME/.orbstack/bin:$PATH"
DIR="$(cd "$(dirname "$0")" && pwd)"; cd "$DIR"
CADDYFILE="${CADDYFILE:-/opt/homebrew/etc/Caddyfile}"
if [ "$(uname)" = Darwin ]; then MAC=1; else MAC=""; fi
command -v docker >/dev/null || { echo "Docker isn't available. $([ "$MAC" ] && echo "Open OrbStack" || echo "Install it"), then run this again."; exit 1; }
docker info >/dev/null 2>&1 || {
  if [ "$MAC" ]; then echo "OrbStack isn't running. Open it, then run this again."
  else echo "Docker isn't running, or $(id -un) isn't allowed to use it. Once \"docker info\" works, run this again."; fi; exit 1
}

# Every release has the finished page in it. A copy of the work in progress doesn't.
if [ ! -s app/dist/index.html ]; then
  echo "The page is missing from app/dist. The main branch has it: git switch main && git pull, then run this again."
  echo "On another branch, build it first, which needs Node: cd web && npm ci && npm run build"; exit 1
fi

# Waits up to $1 seconds for printshop to answer. That isn't enough: the page and the files it loads have to be there too.
page_works() {
  local page files file
  page="$(curl -sf -m 5 http://127.0.0.1:8098/)" || return 1
  files="$(grep -oE '/assets/[A-Za-z0-9_.-]+' <<< "$page")" || return 1
  for file in $files; do curl -sf -m 5 -o /dev/null "http://127.0.0.1:8098$file" || return 1; done
}
it_starts() {
  local ok=""
  for _ in $(seq "$1"); do curl -sf -m 2 http://127.0.0.1:8098/api/ping >/dev/null && { ok=1; break; }; sleep 1; done
  [ -n "$ok" ] || { echo "   It didn't start. Last log lines:"; docker compose logs --tail 20; exit 1; }
  page_works || { echo "   It started, but its page doesn't load. app/dist is incomplete or from another version."; exit 1; }
}

# Only for update.sh, which has everything ready: starts it with the choices made before. Asks nothing, and leaves the
# names, Caddy and update.sh's own place alone.
if [ "${1:-}" = --update ]; then
  docker compose up -d --force-recreate --no-build --remove-orphans
  it_starts 120; exit
fi

# Where the page asks for updates, and where it sees how one is going. Made here, or Docker would make them its own.
mkdir -p updates/ask updates/status && chmod 700 updates
bash ./update.sh --wait
ln -s "$$" updates/lock 2>/dev/null || { echo "An update has just started. Run this again when it's done."; exit 1; }
trap 'rm -f updates/lock' EXIT
if grep -qs '"step": "stuck"' updates/status/update.json; then
  echo "The last update failed and couldn't be undone by itself. This tries to start printshop again."
  echo "What went wrong is in updates/update.log, and copies of your data from before it are in updates/before."
fi

echo "1. Container"
mkdir -p data/no-prints && chmod 700 data
# Asked once. After that it's in Settings, at the bottom of the page.
if [ ! -f data/settings.json ] && [ -t 0 ]; then
  read -r -p "   Show what the filament for each print cost? [y/N] " COST || COST=""
  case "$COST" in [Yy]*) COST=true ;; *) COST=false ;; esac
  printf '{"cost": %s}\n' "$COST" > data/settings.json
fi
# The folder of projects is kept from last time too. PRINTS= ./setup.sh goes back to the one in iCloud Drive.
ICLOUD="$HOME/Library/Mobile Documents/com~apple~CloudDocs/3D Prints"; ON=1
PRINTS="${PRINTS-$(sed -n 's/^PRINTS_DIR="\(.*\)"$/\1/p' .env 2>/dev/null || true)}"
if [ -z "$PRINTS" ] || [ "$PRINTS" = "$DIR/data/no-prints" ]; then PRINTS="$ICLOUD"; fi
if [ "$PRINTS" != "$ICLOUD" ] && [ ! -d "$PRINTS" ]; then
  echo "The folder of projects isn't there: $PRINTS"
  echo "Connect its disk and run this again, or choose another with PRINTS=/path/to/folder ./setup.sh"; exit 1
fi
[ -d "$PRINTS" ] || { ON=0; PRINTS="$DIR/data/no-prints"
  if [ "$MAC" ]; then echo "   no \"3D Prints\" folder in iCloud Drive, so projects are off"
  else echo "   no projects folder, so projects are off. To choose one: PRINTS=/path/to/folder ./setup.sh"; fi; }
TZV="$(readlink /etc/localtime 2>/dev/null | sed 's|.*zoneinfo/||')"
# The web address and the demo link are kept from last time unless new ones are given
PUBLIC_HOST="${PUBLIC_HOST-$(sed -n 's/^PUBLIC_HOST=//p' .env 2>/dev/null || true)}"
[[ "$PUBLIC_HOST" =~ ^[A-Za-z0-9.-]*$ ]] || { echo "PUBLIC_HOST should be just a name, like printshop.example.com"; exit 1; }
DEMO_URL="${DEMO_URL-$(sed -n 's/^DEMO_URL=//p' .env 2>/dev/null || true)}"
[[ "$DEMO_URL" =~ ^(https?://[A-Za-z0-9./:_-]+)?$ ]] || { echo "DEMO_URL should be a full address, like https://demo.example.com"; exit 1; }
LOCAL_HTTPS="${LOCAL_HTTPS-$(sed -n 's/^LOCAL_HTTPS=//p' .env 2>/dev/null || true)}"
[[ "$LOCAL_HTTPS" =~ ^[01]?$ ]] || { echo "LOCAL_HTTPS should be 1 or 0"; exit 1; }
if [ "$LOCAL_HTTPS" = 1 ] && [ -z "$MAC" ]; then echo "LOCAL_HTTPS only works on a Mac so far."; exit 1; fi
if [ "$LOCAL_HTTPS" = 1 ] && [ -n "$PUBLIC_HOST" ]; then echo "https://$PUBLIC_HOST already has https, so LOCAL_HTTPS isn't needed."; LOCAL_HTTPS=0; fi
# Whether the page may install updates. Asked once, on a release and where something can start update.sh.
UPDATES="${UPDATES-$(sed -n 's/^UPDATES=//p' .env 2>/dev/null || true)}"
[[ "$UPDATES" =~ ^[01]?$ ]] || { echo "UPDATES should be 1 or 0"; exit 1; }
can_watch() { [ "$MAC" ] || systemctl --user show-environment >/dev/null 2>&1; }
if [ -z "$UPDATES" ] && [ -t 0 ] && can_watch && grep -qs '"release":true' app/dist/version.json; then
  echo "   printshop can install its own updates when you click Install in the page. A small script on this"
  echo "   computer then does it, and goes back to the old version if the new one doesn't start."
  read -r -p "   Allow that? [y/N] " UPDATES || UPDATES=""
  case "$UPDATES" in [Yy]*) UPDATES=1 ;; *) UPDATES=0 ;; esac
fi
if [ "$UPDATES" = 1 ] && ! can_watch; then
  echo "   nothing here can start update.sh (that takes macOS or systemd), so the page shows the commands instead"; UPDATES=0
fi
# For the commands the page shows when there's an update
INSTALL_DIR="$(printf %s "$DIR" | sed 's/[\\"$]/\\&/g')"
printf 'PUID=%s\nPGID=%s\nTZ=%s\nPRINTS_ON=%s\nPRINTS_DIR="%s"\nPUBLIC_HOST=%s\nDEMO_URL=%s\nLOCAL_HTTPS=%s\nINSTALL_DIR="%s"\nUPDATES=%s\n' "$(id -u)" "$(id -g)" "${TZV:-UTC}" "$ON" "$PRINTS" "$PUBLIC_HOST" "$DEMO_URL" "$LOCAL_HTTPS" "$INSTALL_DIR" "$UPDATES" > .env
if [ "$LOCAL_HTTPS" = 1 ]; then ./https.sh; fi
if ! docker image inspect printshop:local >/dev/null 2>&1; then echo "   building it, which takes a minute or two the first time"; fi
docker compose build --quiet
docker compose up -d --force-recreate
it_starts 30
echo "   running"

if [ "$MAC" ]; then
  echo "2. Caddy (web addresses)"
  add_site() {   # $1 = text that shows it's already there, $2 = the block, $3 = name to print
    if grep -qF "$1" "$CADDYFILE"; then echo "   $3: already there"; return; fi
    BK="$CADDYFILE.bak-printshop-$(date +%Y%m%d-%H%M%S)-$RANDOM"; cp "$CADDYFILE" "$BK"
    printf '%b' "$2" >> "$CADDYFILE"
    if caddy validate --config "$CADDYFILE" --adapter caddyfile >/dev/null 2>&1 && caddy reload --config "$CADDYFILE" --adapter caddyfile >/dev/null 2>&1; then
      echo "   $3: added (backup: $BK)"
    else
      cp "$BK" "$CADDYFILE"; echo "   $3: Caddy rejected the change, so your Caddyfile was put back"
    fi
  }
  add_site 'http://printshop.local' '\nhttp://printshop.local {\n\t@outside not remote_ip private_ranges\n\tabort @outside\n\treverse_proxy 127.0.0.1:8098\n}\n' printshop.local
  # At home with https, using the certificate from https.sh
  if [ "$LOCAL_HTTPS" = 1 ]; then
    add_site 'https://printshop.local' "\nhttps://printshop.local {\n\ttls \"$DIR/https/site.crt\" \"$DIR/https/site.key\"\n\t@outside not remote_ip private_ranges\n\tabort @outside\n\treverse_proxy 127.0.0.1:8098\n}\n" "https://printshop.local"
  fi
  # From anywhere, with a passkey. The mark tells printshop to ask for one; Caddy overwrites it, so it can't be faked.
  if [ -n "$PUBLIC_HOST" ]; then
    add_site "$PUBLIC_HOST" "\n$PUBLIC_HOST {\n\theader Strict-Transport-Security max-age=31536000\n\treverse_proxy 127.0.0.1:8098 {\n\t\theader_up X-Printshop-Public 1\n\t}\n}\n" "$PUBLIC_HOST"
  fi

  echo "3. Name on this Mac"
  if grep -qE '^[^#]*[[:space:]]printshop\.local([[:space:]]|$)' /etc/hosts; then echo "   already there"; else
    echo "   needs your Mac password to add one line to /etc/hosts"
    echo "127.0.0.1 printshop.local" | sudo tee -a /etc/hosts >/dev/null
    sudo dscacheutil -flushcache; sudo killall -HUP mDNSResponder 2>/dev/null || true
  fi

  echo "4. Name for your laptop and phone"
  L=local.printshop-bonjour; P="$HOME/Library/LaunchAgents/$L.plist"; mkdir -p "$HOME/Library/LaunchAgents"
  for old in "$HOME"/Library/LaunchAgents/*.printshop-bonjour.plist; do   # from before it had this name
    [ -f "$old" ] && [ "$old" != "$P" ] || continue
    launchctl bootout "gui/$(id -u)/$(basename "$old" .plist)" 2>/dev/null || true; rm "$old"
  done
  cat > "$P" <<PL
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>Label</key><string>$L</string>
  <key>ProgramArguments</key><array><string>/bin/bash</string><string>$DIR/bonjour.sh</string></array>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
</dict></plist>
PL
  launchctl bootout "gui/$(id -u)/$L" 2>/dev/null || true
  for _ in 1 2 3 4 5; do launchctl bootstrap "gui/$(id -u)" "$P" 2>/dev/null && break; sleep 1; done
  launchctl print "gui/$(id -u)/$L" >/dev/null 2>&1 && echo "   on" || echo "   couldn't start it; the page still works on this Mac"
fi

if [ "$ON" = 1 ]; then
  if [ "$MAC" ]; then echo "5. 3D Prints folder"; else echo "2. Projects folder"; fi
  docker compose exec -T printshop python -c "import os; print('   connected,', sum(1 for e in os.scandir('/prints') if e.is_dir() and e.name[0] != '.'), 'projects')" 2>/dev/null \
    || if [ "$MAC" ]; then echo "   macOS is blocking it. In System Settings > Privacy & Security > Files & Folders, turn on iCloud Drive for OrbStack, then run this again."
       else echo "   can't read it. Check that $(id -un) may open $PRINTS, then run this again."; fi
fi

# What starts update.sh when the page asks for an update, and after a restart, to finish one that was cut off
AGENT=local.printshop-update
if [ "$UPDATES" = 1 ] || [ -e "$HOME/Library/LaunchAgents/$AGENT.plist" ] || [ -e "$HOME/.config/systemd/user/printshop-update.path" ]; then
  echo "Updates from the page"
  if [ "$MAC" ]; then
    P="$HOME/Library/LaunchAgents/$AGENT.plist"
    launchctl bootout "gui/$(id -u)/$AGENT" 2>/dev/null || true
    if [ "$UPDATES" = 1 ]; then
      XDIR="$(printf %s "$DIR" | sed 's/&/\&amp;/g; s/</\&lt;/g; s/>/\&gt;/g')"
      cat > "$P" <<PL
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>Label</key><string>$AGENT</string>
  <key>ProgramArguments</key><array><string>/bin/bash</string><string>$XDIR/update.sh</string></array>
  <key>WatchPaths</key><array><string>$XDIR/updates/ask</string></array>
  <key>RunAtLoad</key><true/>
  <key>ThrottleInterval</key><integer>1</integer>
</dict></plist>
PL
      for _ in 1 2 3 4 5; do launchctl bootstrap "gui/$(id -u)" "$P" 2>/dev/null && break; sleep 1; done
    else rm -f "$P"; echo "   off"; fi
  else
    U="$HOME/.config/systemd/user"
    systemctl --user disable --now printshop-update.path printshop-update.service 2>/dev/null || true
    if [ "$UPDATES" = 1 ]; then
      UDIR="${DIR//%/%%}"; QDIR="$(printf %s "$UDIR" | sed 's/[\\"]/\\&/g; s/\$/$$/g')"; mkdir -p "$U"
      printf '%s\n' '[Unit]' 'Description=Installs an update of printshop that was asked for in its page' 'StartLimitIntervalSec=0' \
        '[Service]' 'Type=oneshot' "ExecStart=/bin/bash \"$QDIR/update.sh\"" '[Install]' 'WantedBy=default.target' > "$U/printshop-update.service"
      printf '%s\n' '[Unit]' 'Description=Waits for the page of printshop to ask for an update' \
        '[Path]' "PathExists=$UDIR/updates/ask/request" '[Install]' 'WantedBy=default.target' > "$U/printshop-update.path"
      systemctl --user daemon-reload
      systemctl --user enable --now printshop-update.path 2>/dev/null || true
      systemctl --user enable printshop-update.service 2>/dev/null || true
      # Without this it only works while you're signed in
      ME="$(id -un)"
      [ "$(loginctl show-user "$ME" -p Linger --value 2>/dev/null)" = yes ] || loginctl enable-linger "$ME" 2>/dev/null ||
        echo "   to have it work while you're signed out too: sudo loginctl enable-linger $ME"
    else rm -f "$U/printshop-update.path" "$U/printshop-update.service"; systemctl --user daemon-reload; echo "   off"; fi
  fi
fi
rm -f updates/lock; trap - EXIT   # from here on it may start
if [ "$UPDATES" = 1 ]; then   # ask it for an answer, the way the page does
  rm -rf updates/status/test updates/ask/request
  ASK="$(od -An -N4 -tx1 /dev/urandom | tr -d ' \n')"; ANSWER=""
  printf '%s\ntest\n' "$ASK" > updates/asking && mv updates/asking updates/ask/request   # never written in there: it could hold a link
  for _ in $(seq 15); do ANSWER="$(cat updates/status/test 2>/dev/null || true)"; [ "${ANSWER%% *}" != "$ASK" ] || break; ANSWER=""; sleep 1; done
  rm -rf updates/ask/request
  case "$ANSWER" in
    *ok) echo "   on" ;;
    *no-docker) echo "   it answers, but can't reach Docker. Until it can, update with git pull && ./setup.sh" ;;
    *) echo "   it doesn't answer, so update with git pull && ./setup.sh"
      if [ "$MAC" ]; then echo "   macOS keeps it out of Documents, Desktop and Downloads. If printshop is in one of those, move it and run this again."; fi ;;
  esac
fi
echo; echo "Done."
if [ "$LOCAL_HTTPS" = 1 ]; then echo "Open http://printshop.local/https on each device, to turn on the 3D view there"
elif [ -z "$PUBLIC_HOST" ]; then if [ "$MAC" ]; then echo "Open http://printshop.local"; else echo "Open http://localhost:8098 on this computer"; fi
elif ! grep -q '"public"' data/auth.json 2>/dev/null && [ -t 0 ]; then echo "Next, set up sign-in for https://$PUBLIC_HOST:"; ./passkey.sh
elif [ "$MAC" ]; then echo "Open https://$PUBLIC_HOST (printshop.local sends you there)"
else echo "Open https://$PUBLIC_HOST, or http://localhost:8098 on this computer"; fi
if [ -z "$MAC" ] && [ -n "$PUBLIC_HOST" ]; then
  echo "Setup only arranges that web address on a Mac. Here, have your web server pass it on to 127.0.0.1:8098, and always"
  echo "set the header X-Printshop-Public to 1. Without that header, strangers may get in without signing in."
fi
