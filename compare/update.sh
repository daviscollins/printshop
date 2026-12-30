#!/bin/bash
# Installs earlier releases, updates them to what's in this folder the way each release does it, and goes back. Every one is on
# a computer of its own: a container with its own Docker, which can't reach a printer, Bambu or this computer's
# containers. Everything's gone afterwards.
#   compare/update.sh                 everything
#   compare/update.sh from-the-page   only what has that in its name, after publishing, which the rest needs
set -euo pipefail
cd "$(dirname "$0")/.."; HERE="$PWD"
NAME=printshop-update; NEW=1.99.0 BROKEN=1.99.1 LAST=1.6.2   # LAST is the newest release with the earlier server
TMP="$(mktemp -d)"; SHARED="$TMP/shared"; mkdir "$SHARED"
clean_up() {
  docker ps -aq --filter "label=$NAME" | xargs docker rm -fv > /dev/null 2>&1 || true
  docker network rm "$NAME" > /dev/null 2>&1 || true
  rm -rf "$TMP"
}
trap clean_up EXIT

# ── releases with what's in this folder, made in a copy of the project ──

echo "Making the releases"
git clone -q --no-checkout "$HERE" "$TMP/made" 2> /dev/null; cd "$TMP/made"
git config user.name test; git config user.email test@example.com; git remote remove origin
git update-ref refs/heads/main "v$LAST^{commit}"
git update-ref refs/heads/work "$(git -C "$HERE" rev-parse HEAD)"; git symbolic-ref HEAD refs/heads/work
(cd "$HERE" && git ls-files -coz --exclude-standard | while IFS= read -r -d '' file; do [ ! -e "$file" ] || printf '%s\0' "$file"; done | tar --null -T - -cf -) | tar -xf -
# Its ready-made containers come from a registry of this script's own
sed -i.bak 's|ghcr.io/daviscollins/|localhost:5000/|' compose.yaml; rm compose.yaml.bak
git add -A; git commit -qm "What's in the folder now"
git branch -qf rust; git branch -qf dev
MAIN="$(git rev-parse main)"
./release.sh --test "$NEW-test.1" > "$TMP/said" 2>&1 & TEST=$!
wait $TEST || { cat "$TMP/said"; exit 1; }
[ "$(git rev-parse main)" = "$MAIN" ] || { echo "✗ a test release moved main"; exit 1; }
./release.sh "$NEW" > "$TMP/said" 2>&1 || { cat "$TMP/said"; exit 1; }
# One more, with a server that doesn't start
git checkout -q -B broken "v$NEW"
sed -i.bak 's|"printshop", "serve"|"printshop", "nonsense"|' compose.yaml; rm compose.yaml.bak
printf '{"version":"%s","release":true}' "$BROKEN" > app/dist/version.json
git add -A; git commit -qm "Doesn't start"; git tag -a "v$BROKEN" -m broken
git clone -q --bare "$TMP/made" "$SHARED/releases"
git -C "$SHARED/releases" symbolic-ref HEAD refs/heads/main

# ── the computers ──

cd "$HERE"
docker build -q -f compare/update/computer.Dockerfile -t "$NAME:local" compare/update > /dev/null
docker network create --label "$NAME" "$NAME" > /dev/null
docker run -d --rm --label "$NAME" --name "$NAME-registry" --network "$NAME" registry:2 > /dev/null
computer() {   # computer NAME what somebody does
  local name="$1"; shift
  # Only a container that may do everything can have a Docker of its own
  docker run --rm --privileged --label "$NAME" --name "$NAME-$name" --network "$NAME" -v /var/lib/docker \
    -v "$SHARED/releases:/releases:ro" -v "$HERE/compare/data:/made-up:ro" \
    -e NEW_RELEASE="$NEW" -e LAST_RELEASE="$LAST" -e BROKEN_RELEASE="$BROKEN" "$NAME:local" /computer.sh "$@" > "$TMP/$name.log" 2>&1
}
tell() { sed "s/^/  /" "$TMP/$1.log"; }

echo "publish"; computer publish publish || { tell publish; exit 1; }; tell publish
NAMES=() RUNNING=() FAILED=""
begin() { [[ "$1" == *"${WANTED:-}"* ]] || return 0; computer "$@" & RUNNING+=($!); NAMES+=("$1"); }
WANTED="${1:-}"
begin ready-made ready-made
begin from-1.0.0 by-hand 1.0.0
begin from-1.3.0 by-hand 1.3.0
begin from-the-page from-the-page
begin broken broken
begin test-release test-release
for i in "${!RUNNING[@]}"; do
  if wait "${RUNNING[$i]}"; then echo "${NAMES[$i]}"; else echo "✗ ${NAMES[$i]}"; FAILED=1; fi
  tell "${NAMES[$i]}"
done
[ -z "$FAILED" ] || { echo "Some failed"; exit 1; }
echo "All of them work"
