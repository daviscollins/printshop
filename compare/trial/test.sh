#!/bin/bash
# Tries trial.sh on somebody else's computer: a container with its own Docker, a made-up household, and a made-up printer
# that prints something every 40 seconds. Nothing here touches this computer's printshop. Everything's gone afterwards.
#   compare/trial/test.sh             everything
#   compare/trial/test.sh one-only    only what has that in its name
set -euo pipefail
cd "$(dirname "$0")/../.."; HERE="$PWD"
NAME=printshop-trial-test; TMP="$(mktemp -d)"
clean_up() { docker ps -aq --filter "label=$NAME" | xargs docker rm -fv > /dev/null 2>&1 || true; rm -rf "$TMP"; }
trap clean_up EXIT

docker build -q -f compare/update/computer.Dockerfile -t printshop-update:local compare/update > /dev/null & A=$!
docker build -q -t "$NAME:python" docker > /dev/null & B=$!
docker build -q -t "$NAME:rust" server > /dev/null & C=$!
docker build -q -t "$NAME:net" net > /dev/null & D=$!
for one in $A $B $C $D; do wait "$one"; done
docker save -o "$TMP/images" "$NAME:python" "$NAME:rust" "$NAME:net"
mkdir "$TMP/new" "$TMP/owner"
git ls-files -coz --exclude-standard | while IFS= read -r -d '' file; do [ ! -e "$file" ] || printf '%s\0' "$file"; done | tar --null -T - -cf - | tar -xf - -C "$TMP/new"
git archive dev | tar -xf - -C "$TMP/owner"   # what the owner's printshop has
chmod -R a+rX "$TMP"

NAMES=() RUNNING=() FAILED=""
begin() {
  [[ "$1" == *"${WANTED:-}"* ]] || return 0
  # Only a container that may do everything can have a Docker of its own
  docker run --rm --privileged --label "$NAME" --name "$NAME-$1" -v /var/lib/docker -v "$TMP:/given:ro" printshop-update:local \
    bash /given/new/compare/trial/computer.sh "$1" > "$TMP/$1.log" 2>&1 & RUNNING+=($!); NAMES+=("$1")
}
WANTED="${1:-}"
begin whole-trial; begin one-only; begin doesnt-start; begin undo
for i in "${!RUNNING[@]}"; do
  if wait "${RUNNING[$i]}"; then echo "${NAMES[$i]}"; else echo "✗ ${NAMES[$i]}"; FAILED=1; fi
  sed 's/^/  /' "$TMP/${NAMES[$i]}.log"
done
[ -z "$FAILED" ] || { echo "Some failed"; exit 1; }
echo "All of them work"
