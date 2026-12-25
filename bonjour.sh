#!/bin/bash
# Announces printshop.local on the home network so the laptop and phone can find it.
# Runs on the Mac itself because a container can't do this.
pid=""; cur=""
trap '[ -n "$pid" ] && kill "$pid" 2>/dev/null; exit 0' TERM INT
while true; do
  ip=""
  for i in en0 en1 en2; do ip="$(ipconfig getifaddr "$i" 2>/dev/null)" && [ -n "$ip" ] && break; done
  if [ -n "$ip" ] && { [ "$ip" != "$cur" ] || ! kill -0 "$pid" 2>/dev/null; }; then
    [ -n "$pid" ] && kill "$pid" 2>/dev/null
    dns-sd -P printshop _http._tcp local 80 printshop.local "$ip" >/dev/null 2>&1 &
    pid=$!; cur="$ip"
  fi
  sleep 60 & wait $!
done
