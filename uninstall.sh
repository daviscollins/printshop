#!/bin/bash
# Takes away what setup.sh, of any release, added to this computer: ./uninstall.sh
# This folder stays, with the library in data/. Nothing in the projects folder is touched. It's safe to run again, also
# after it was stopped halfway.
# Only for printshop in containers. The Mac app has Uninstall in its own window.
set -uo pipefail
export PATH="/opt/homebrew/bin:/usr/local/bin:$HOME/.orbstack/bin:$PATH"
DIR="$(cd "$(dirname "$0")" && pwd)"; cd "$DIR" || exit 1
CADDYFILE="${CADDYFILE:-/opt/homebrew/etc/Caddyfile}"; HOSTS="${HOSTS_FILE:-/etc/hosts}" # only the tests set the second
if [ "$(uname)" = Darwin ]; then MAC=1; else MAC=""; fi
AGENTS="$HOME/Library/LaunchAgents"; UNITS="$HOME/.config/systemd/user"; HOSTS_LINE="127.0.0.1 printshop.local"
LEFT=(); leave() { LEFT+=("$1"); }
set_to() { sed -n "s/^$1=//p" .env 2>/dev/null | head -1; }
# Only what starts something in this folder: there may be another printshop on this computer. setup.sh escapes one of them
here_too() { grep -qF -e "<string>$DIR/$2</string>" -e "<string>$(printf %s "$DIR" | sed 's/&/\&amp;/g; s/</\&lt;/g; s/>/\&gt;/g')/$2</string>" "$1" 2>/dev/null; }

# ── what's here ──

command -v docker >/dev/null && docker info >/dev/null 2>&1 || {
  echo "Docker isn't running, so the containers can't be removed. Start it, then run this again."; exit 1; }
# Another copy of this folder may be the one that's installed
theirs="$(docker inspect -f '{{index .Config.Labels "com.docker.compose.project.working_dir"}}' printshop 2>/dev/null)" || theirs=""
if [ -n "$theirs" ] && [ "$theirs" != "$DIR" ] && ! [ "$theirs" -ef "$DIR" ]; then
  echo "printshop is installed from another folder. Run uninstall.sh there: $theirs"; exit 1
fi
agents=()
for file in "$AGENTS"/*.printshop-bonjour.plist; do if here_too "$file" bonjour.sh; then agents+=("$file"); fi; done
if here_too "$AGENTS/local.printshop-update.plist" update.sh; then agents+=("$AGENTS/local.printshop-update.plist"); fi
units=""; if [ -z "$MAC" ] && grep -qF "$(printf %s "${DIR//%/%%}" | sed 's/[\\"]/\\&/g; s/\$/$$/g')/update.sh" "$UNITS/printshop-update.service" 2>/dev/null; then units=1; fi

# The blocks as setup.sh writes them, to the letter. One that was changed by hand isn't printshop's to remove.
end=$'\n\t@outside not remote_ip private_ranges\n\tabort @outside\n\treverse_proxy 127.0.0.1:8098\n}\n'
blocks=($'\nhttp://printshop.local {'"$end"
  $'\nhttps://printshop.local {\n\ttls "'"$DIR/https/site.crt\" \"$DIR/https/site.key\"$end")
host="$(set_to PUBLIC_HOST)"
[ -z "$host" ] || blocks+=($'\n'"$host"$' {\n\theader Strict-Transport-Security max-age=31536000\n\treverse_proxy 127.0.0.1:8098 {\n\t\theader_up X-Printshop-Public 1\n\t}\n}\n')
before="" after=""
if [ -n "$MAC" ] && [ -f "$CADDYFILE" ]; then
  before="$(cat "$CADDYFILE"; printf x)"; before="${before%x}"; after="$before"
  for block in "${blocks[@]}"; do after="${after/"$block"/}"; done
fi
backups=(); if [ -n "$MAC" ]; then for file in "$CADDYFILE".bak-printshop-*; do if [ -f "$file" ]; then backups+=("$file"); fi; done; fi
hosts=""; if [ -n "$MAC" ] && grep -qxF "$HOSTS_LINE" "$HOSTS" 2>/dev/null; then hosts=1; fi

echo "This removes from this computer:"
echo "  - printshop's containers, their network and images"
for file in ${agents[@]+"${agents[@]}"}; do echo "  - $file"; done
[ -z "$units" ] || echo "  - printshop-update, from $UNITS"
[ "$before" = "$after" ] || echo "  - printshop's blocks in $CADDYFILE"
[ "${#backups[@]}" = 0 ] || echo "  - ${#backups[@]} backups that setup made, $CADDYFILE.bak-printshop-…"
[ -z "$hosts" ] || echo "  - \"$HOSTS_LINE\" in $HOSTS, which needs your password"
echo "These stay:"
echo "  - this folder, $DIR, with your library in data"
echo "  - your projects folder, and $([ "$MAC" ] && echo "OrbStack or Docker, and Caddy" || echo Docker)"
read -r -p "Uninstall? [y/N] " answer || answer=""
case "$answer" in [Yy]*) ;; *) echo "Nothing was changed."; exit 0 ;; esac

# ── removing ──

# Not in the middle of an update. setup.sh takes the same lock
if [ -d updates ]; then
  ln -s "$$" updates/lock 2>/dev/null || {
    other="$(readlink updates/lock)"
    if [[ "$other" =~ ^[0-9]+$ ]] && ps -o command= -p "$other" 2>/dev/null | grep -qE '(update|setup)\.sh'; then
      echo "An update is being installed. Run this again when it's done."; exit 1; fi
    rm -f updates/lock; ln -s "$$" updates/lock; }
  trap 'rm -f updates/lock' EXIT
fi
# What starts printshop's scripts goes first, so that nothing comes back
for file in ${agents[@]+"${agents[@]}"}; do
  launchctl bootout "gui/$(id -u)/$(basename "$file" .plist)" 2>/dev/null || true
  rm -f "$file" || leave "$file couldn't be removed."
done
if [ -n "$units" ]; then
  systemctl --user disable --now printshop-update.path printshop-update.service 2>/dev/null || true
  rm -f "$UNITS/printshop-update.path" "$UNITS/printshop-update.service"; systemctl --user daemon-reload 2>/dev/null || true
  [ "$(loginctl show-user "$(id -un)" -p Linger --value 2>/dev/null)" != yes ] ||
    leave "Programs of yours may run while you're signed out. If only printshop needed that: loginctl disable-linger"
fi

docker compose down --remove-orphans >/dev/null 2>&1 || leave "The containers couldn't be removed. To see why: docker compose down"
for image in printshop:local printshop-net:local printshop:before printshop-net:before; do
  ! docker image inspect "$image" >/dev/null 2>&1 || docker image rm "$image" >/dev/null 2>&1 || leave "The image $image is still in use."
done

if [ "$before" != "$after" ]; then
  was="$(mktemp)"; cp -p "$CADDYFILE" "$was"
  # Caddy takes an empty line for a file, but not nothing at all
  printf %s "${after:-$'\n'}" > "$CADDYFILE"
  if caddy validate --config "$CADDYFILE" --adapter caddyfile >/dev/null 2>&1; then
    caddy reload --config "$CADDYFILE" --adapter caddyfile >/dev/null 2>&1 || leave "Caddy didn't take over the change. Restart it: brew services restart caddy"
  elif cat "$was" > "$CADDYFILE"; then leave "Caddy didn't accept $CADDYFILE without printshop's blocks, so it was put back."; fi
  rm -f "$was"
fi
if [ -n "$MAC" ] && grep -qsE '127\.0\.0\.1:8098|printshop\.local([^-]|$)' "$CADDYFILE"; then
  leave "$CADDYFILE still has lines about printshop that setup didn't write like that:"
  leave "$(grep -nE '127\.0\.0\.1:8098|printshop\.local([^-]|$)' "$CADDYFILE" | sed 's/^/    line /')"
else
  for file in ${backups[@]+"${backups[@]}"}; do rm -f "$file"; done
fi
if [ -n "$hosts" ]; then
  if sudo sed -i '' "/^$(printf %s "$HOSTS_LINE" | sed 's/\./\\./g')\$/d" "$HOSTS"; then
    sudo dscacheutil -flushcache; sudo killall -HUP mDNSResponder 2>/dev/null || true
  else leave "\"$HOSTS_LINE\" is still in $HOSTS."; fi
fi

# ── what's left ──

if [ -n "$host" ]; then leave "Passkeys for $host are in your passwords, on each device."; fi
if [ -s https/ca.crt ]; then leave "Devices that were told to trust printshop's certificate still do. It's called \"printshop at home\", in each one's settings."; fi
leave "Docker's build cache may still hold parts of printshop. To empty it, for everything: docker builder prune"
leave "The Mac app, or the helper, on other Macs: open it there and click Uninstall."
echo; echo "printshop is uninstalled. Still there:"
for line in "${LEFT[@]}"; do case "$line" in "    "*) echo "$line" ;; *) echo "  - $line" ;; esac; done
echo "To delete your library too, move this folder to the Trash: $DIR"
