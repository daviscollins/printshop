#!/bin/bash
# Announces printshop.local on the home network so the laptop and phone can find it.
# With a name, announces <name>.local instead: dev-site.sh does that for printshop-dev.local.
# Runs on the Mac itself because a container can't do this.
DIR="$(cd "$(dirname "$0")" && pwd)"; pid=""; cur=""; checked=""
NAME="${1:-printshop}"
trap '[ -n "$pid" ] && kill "$pid" 2>/dev/null; exit 0' TERM INT
while true; do
  ip=""
  for i in en0 en1 en2; do ip="$(ipconfig getifaddr "$i" 2>/dev/null)" && [ -n "$ip" ] && break; done
  if [ -n "$ip" ] && { [ "$ip" != "$cur" ] || ! kill -0 "$pid" 2>/dev/null; }; then
    [ -n "$pid" ] && kill "$pid" 2>/dev/null
    dns-sd -P "$NAME" _http._tcp local 80 "$NAME.local" "$ip" >/dev/null 2>&1 &
    pid=$!; cur="$ip"
  fi
  # Once a day, renew the certificate for https://printshop.local if it's about to run out
  if [ "$checked" != "$(date +%F)" ]; then
    checked="$(date +%F)"
    if [ "$NAME" = printshop ]; then
      if grep -qsx 'LOCAL_HTTPS=1' "$DIR/.env"; then "$DIR/https.sh" || true; fi
    elif [ -d "$DIR/https/$NAME" ]; then "$DIR/https.sh" "$NAME.local" || true; fi
  fi
  sleep 60 & wait $!
done
