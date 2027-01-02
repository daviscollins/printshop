#!/bin/bash
# Tests uninstall.sh on throwaway copies, with stand-ins for Docker, Caddy, launchd and sudo: tests/uninstall.sh
# Only for a Mac so far. Nothing outside a temporary folder is touched.
set -uo pipefail
CODE="$(cd "$(dirname "$0")/.." && pwd)"; ROOT="$(mktemp -d)"; trap 'rm -rf "$ROOT"' EXIT
failed=0; expect() { if eval "$2"; then :; else failed=1; echo "✗ $CASE: $1"; fi; }

new_case() {
  CASE="$1"; W="$ROOT/$1"; P="$W/print & shop"; mkdir -p "$W/bin" "$P/data" "$P/updates/ask" "$W/home/Library/LaunchAgents" "$W/prints/Frog"
  export W HOME="$W/home" CADDYFILE="$W/Caddyfile" HOSTS_FILE="$W/hosts"
  sed 's|^export PATH=.*|export PATH="$W/bin:/usr/bin:/bin:/usr/sbin:/sbin"|' "$CODE/uninstall.sh" > "$P/uninstall.sh"
  grep -q '^export PATH="$W/bin' "$P/uninstall.sh" || { echo "couldn't keep the real programs out"; exit 1; }
  echo library > "$P/data/library.json"; echo notes > "$W/prints/Frog/project.json"; echo "PUBLIC_HOST=shop.example.test" > "$P/.env"
  printf 'example.com {\n\tfile_server\n}\n' > "$W/Caddyfile.own"; cp "$W/Caddyfile.own" "$CADDYFILE"
  # The very lines of setup.sh, so that a change there shows here
  DIR="$P" PUBLIC_HOST=shop.example.test
  add_site() { printf '%b' "$2" >> "$CADDYFILE"; touch "$CADDYFILE.bak-printshop-$RANDOM$RANDOM"; }
  eval "$(grep -E "^ +add_site " "$CODE/setup.sh")"; unset DIR
  printf '127.0.0.1 localhost\n127.0.0.1 printshop.local\n127.0.0.1 printshop-dev.local\n' > "$HOSTS_FILE"
  for name in com.old.printshop-bonjour local.printshop-bonjour; do echo "<string>$P/bonjour.sh</string>" > "$HOME/Library/LaunchAgents/$name.plist"; done
  echo "<string>${P//&/&amp;}/update.sh</string>" > "$HOME/Library/LaunchAgents/local.printshop-update.plist"
  echo "<string>/elsewhere/bonjour.sh</string>" > "$HOME/Library/LaunchAgents/other.printshop-bonjour.plist"
  echo x > "$HOME/Library/LaunchAgents/local.printshop-dev-bonjour.plist"
  printf '%s\n' printshop:local printshop-net:local printshop:before others:latest > "$W/images"
  cat > "$W/bin/docker" <<'S'
#!/bin/bash
echo "docker $*" >> "$W/calls"
case "$*" in "inspect -f "*) [ -e "$W/folder" ] && cat "$W/folder" ;; info) [ ! -e "$W/down" ] ;; "image inspect "*) grep -qxF "$3" "$W/images" ;;
  "image rm "*) grep -vxF "$3" "$W/images" > "$W/i"; mv "$W/i" "$W/images" ;; "compose down "*) ;; *) exit 1 ;; esac
S
  printf '#!/bin/bash\necho "caddy $*" >> "$W/calls"\n[ "$1" != validate ] || { [ -s "$CADDYFILE" ] && [ ! -e "$W/picky" ]; }\n' > "$W/bin/caddy"
  printf '#!/bin/bash\necho "sudo $*" >> "$W/calls"\ncase "$1" in sed) "$@" ;; esac\n' > "$W/bin/sudo"
  printf '#!/bin/bash\necho "launchctl $*" >> "$W/calls"\n' > "$W/bin/launchctl"
  chmod +x "$W"/bin/*
}
run() { echo "${1:-y}" | bash "$P/uninstall.sh" > "$W/out" 2>&1; code=$?; }
agents() { ls "$HOME/Library/LaunchAgents" | xargs; }

new_case everything; expect "three blocks were added" '[ "$(grep -c 8098 "$CADDYFILE")" = 3 ]'; run
expect "it worked" '[ $code = 0 ]'
expect "only Caddy's own blocks are left" 'cmp -s "$CADDYFILE" "$W/Caddyfile.own"'
expect "no backups" '! ls "$CADDYFILE".bak-printshop-* >/dev/null 2>&1'
expect "only its line in hosts" '[ "$(cat "$HOSTS_FILE")" = "$(printf "127.0.0.1 localhost\n127.0.0.1 printshop-dev.local")" ]'
expect "only its agents: $(agents)" '[ "$(agents)" = "local.printshop-dev-bonjour.plist other.printshop-bonjour.plist" ]'
expect "only its images" '[ "$(cat "$W/images")" = others:latest ]'
expect "the library and projects" '[ "$(cat "$P/data/library.json" "$W/prints/Frog/project.json" | xargs)" = "library notes" ]'
expect "the lock is gone" '[ ! -L "$P/updates/lock" ]'
expect "says what stays" 'grep -q "Passkeys for shop.example.test" "$W/out" && grep -q "move this folder to the Trash" "$W/out"'
cp "$CADDYFILE" "$W/c"; run; expect "again is fine" '[ $code = 0 ] && cmp -s "$CADDYFILE" "$W/c"'

new_case no; cp "$CADDYFILE" "$W/c"; run n
expect "nothing changed" 'cmp -s "$CADDYFILE" "$W/c" && ! grep -qE "docker compose|image rm|caddy|sudo|launchctl" "$W/calls" && [ "$(ls "$HOME/Library/LaunchAgents" | wc -l | xargs)" = 5 ]'

new_case by-hand; sed -i '' 's/max-age=31536000/max-age=60/' "$CADDYFILE"; run
expect "a changed block stays and is named" 'grep -q "^shop.example.test {" "$CADDYFILE" && grep -q "line .*8098" "$W/out"'
expect "the others go" '! grep -q "printshop.local {" "$CADDYFILE"'
expect "and its backups stay" 'ls "$CADDYFILE".bak-printshop-* >/dev/null 2>&1'

new_case picky; cp "$CADDYFILE" "$W/c"; touch "$W/picky"; run
expect "a file that Caddy refuses is put back" 'cmp -s "$CADDYFILE" "$W/c" && grep -q "put back" "$W/out"'

new_case only-site; grep -v '^example.com\|^\tfile_server' "$CADDYFILE" | tail -n +2 > "$W/c"; cp "$W/c" "$CADDYFILE"; run
expect "nothing but printshop in Caddy" '[ -z "$(tr -d "[:space:]" < "$CADDYFILE")" ] && ! grep -q "put back" "$W/out"'

new_case elsewhere; echo /another/folder > "$W/folder"; cp "$CADDYFILE" "$W/c"; run
expect "another folder's installation stays" '[ $code = 1 ] && cmp -s "$CADDYFILE" "$W/c" && grep -q /another/folder "$W/out" && ! grep -q "compose down" "$W/calls"'

new_case down; touch "$W/down"; run
expect "without Docker nothing happens" '[ $code = 1 ] && [ "$(ls "$HOME/Library/LaunchAgents" | wc -l | xargs)" = 5 ]'

new_case busy; bash -c 'exec -a "bash update.sh" sleep 20' & sleep .3; ln -s $! "$P/updates/lock"; cp "$CADDYFILE" "$W/c"; run
expect "waits for an update" '[ $code = 1 ] && cmp -s "$CADDYFILE" "$W/c" && [ -L "$P/updates/lock" ]'; kill $! 2>/dev/null

[ "$failed" = 0 ] && echo "All passed" || exit 1
