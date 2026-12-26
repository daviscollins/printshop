#!/bin/bash
# Runs the code in this folder as a second printshop at http://localhost:8097, to try it before it's deployed or
# pushed. The live one isn't touched. Run it again after a change.
#   ./preview.sh           with a copy of your library, made the first time and then kept
#   ./preview.sh reset     with a new copy
#   ./preview.sh fresh     as newly installed: nothing at all
#   ./preview.sh stop      takes it down
# It isn't connected to the printer or the Bambu account, and can't change your projects.
set -euo pipefail
export PATH="/opt/homebrew/bin:/usr/local/bin:$HOME/.orbstack/bin:$PATH"
DIR="$(cd "$(dirname "$0")" && pwd)"; cd "$DIR"
# The live installation: this folder, or the one this git worktree belongs to
LIVE="$(cd "$(git rev-parse --git-common-dir)/.." && pwd)"
MODE="${1:-keep}"
case "$MODE" in keep|reset|fresh|stop) ;; *) echo "Use: ./preview.sh [reset|fresh|stop]"; exit 1 ;; esac

compose() { docker compose -f compose.yaml -f compose.preview.yaml "$@"; }
export PUID="$(id -u)" PGID="$(id -g)" TZ="${TZ:-$(readlink /etc/localtime | sed 's|.*zoneinfo/||')}"
export PUBLIC_HOST="" LOCAL_HTTPS="" DEMO_URL="" PRINTS_ON=0 PRINTS_DIR="$DIR/preview/data/no-prints"

if [ "$MODE" = stop ]; then compose down; exit; fi
compose down >/dev/null 2>&1 || true

# The library, history and pictures. Never the files with the printer's code, the Bambu login or the sign-ins.
if [ "$MODE" != keep ] || [ ! -d preview/data ]; then
  rm -rf preview/data
  mkdir -p preview/data/no-prints && chmod 700 preview/data
  if [ "$MODE" != fresh ]; then
    for name in library settings care history prints favorites models saves ideas; do
      [ ! -f "$LIVE/data/$name.json" ] || cp "$LIVE/data/$name.json" preview/data/
    done
    for name in thumbs photos; do [ ! -d "$LIVE/data/$name" ] || cp -R "$LIVE/data/$name" preview/data/; done
  fi
fi

# The live one's folder of projects, unless this is a fresh start
if [ "$MODE" != fresh ]; then
  SET="$(sed -n 's/^PRINTS_DIR="\(.*\)"$/\1/p' "$LIVE/.env" 2>/dev/null || true)"
  if [ -d "$SET" ] && grep -qx 'PRINTS_ON=1' "$LIVE/.env"; then PRINTS_ON=1; PRINTS_DIR="$SET"; fi
fi

[ -d web/node_modules ] || (cd web && npm ci --silent)
(cd web && npx vite build --outDir ../preview/dist --emptyOutDir --logLevel warn)
mkdir -p app/dist             # where the preview's page is mounted; the container can't create it
compose build --quiet
compose up -d
for _ in $(seq 30); do
  if curl -sf -m 2 http://127.0.0.1:8097/api/ping >/dev/null; then echo "Preview: http://localhost:8097"; exit; fi
  sleep 1
done
echo "It didn't start. Last log lines:"; compose logs --tail 20; exit 1
