#!/bin/bash
# Installs the release that was asked for in the page. macOS or Linux starts it when a request appears in updates/ask, and
# when the computer starts, to finish an update that was cut off. setup.sh arranges that if the owner wants it.
# To update by hand: git pull && ./setup.sh
#
# The request comes from the container, so nothing in it is trusted. It's one version number, and all it can lead to is
# the newest release of the project, looked up here. The container can't see this script or the journal, and can only
# read updates/status. See specs/012-in-app-updates/contracts/helper.md.
#
#   ./update.sh          does what was asked, if anything was
#   ./update.sh --wait   for setup.sh: waits for an update that's running, and finishes one that was cut off
set -uo pipefail
export PATH="/opt/homebrew/bin:/usr/local/bin:$HOME/.orbstack/bin:$PATH"
# Only the tests set these
SOURCE="${UPDATE_SOURCE:-https://github.com/daviscollins/printshop.git}"
RELEASES="${UPDATE_RELEASES:-https://github.com/daviscollins/printshop/releases}"
NUMBER='([0-9]{1,6})\.([0-9]{1,6})\.([0-9]{1,6})'
ID="" FROM="" TO="" OLD="" NEW="" IMAGES="" STEP="" REASON="" CHILD=""

# ── what it keeps, in updates/ ──

# Replaces a file in one step, so a power cut never leaves half of one
put() { cat > "$1.new" && mv -f "$1.new" "$1"; }

# One at a time. The lock is a link to the number of the process that has it.
take_turn() {
  local other
  for _ in 1 2; do
    ln -s "$$" updates/lock 2>/dev/null && return 0
    other="$(readlink updates/lock)"
    if [[ "$other" =~ ^[0-9]+$ ]] && ps -o command= -p "$other" 2>/dev/null | grep -qE '(update|setup)\.sh'; then return 1; fi
    rm -f updates/lock   # whoever had it is gone
  done
  return 1
}

# Notes the step for itself, in case it's cut off, and for the page
step() {
  STEP="$1"; REASON="${2:-}"
  printf '%s\n' "id=$ID" "from=$FROM" "to=$TO" "old=$OLD" "new=$NEW" "images=$IMAGES" "step=$STEP" "reason=$REASON" | put updates/journal
  tell
  sync
}
tell() {
  echo "--- $(date '+%Y-%m-%d %H:%M:%S') $STEP $REASON"
  printf '{"id": "%s", "from": "%s", "to": "%s", "step": "%s", "reason": "%s", "at": %s}\n' \
    "$ID" "$FROM" "$TO" "$STEP" "$REASON" "$(date +%s)" | put updates/status/update.json
}
noted() { sed -n "s/^$1=//p" updates/journal | head -1; }

# How it ended
finish() {
  STEP="$1"; REASON="${2:-}"
  rm -rf updates/next
  tell
  rm -f updates/journal
}

# ── helpers ──

# within SECONDS command...   Stops it, and everything it started, when it takes longer
within() {
  local end=$((SECONDS + $1)) code; shift
  set -m; "$@" & CHILD=$!; set +m
  while kill -0 "$CHILD" 2>/dev/null; do
    if [ "$SECONDS" -ge "$end" ]; then echo "took too long: $*"; stop_child; return 124; fi
    sleep 0.2
  done
  wait "$CHILD"; code=$?; CHILD=""
  return "$code"
}
stop_child() {
  [ -n "$CHILD" ] || return 0
  kill -TERM -- "-$CHILD" 2>/dev/null; sleep 1; kill -KILL -- "-$CHILD" 2>/dev/null
  wait "$CHILD" 2>/dev/null; CHILD=""
}

docker_runs() { within 30 docker info >/dev/null 2>&1; }
download() { GIT_TERMINAL_PROMPT=0 git -c http.lowSpeedLimit=1000 -c http.lowSpeedTime=60 fetch -q --no-tags "$@"; }
version_in() { sed -nE 's/^\{"version":"([0-9.]+)","release":true\}$/\1/p' "$1/app/dist/version.json" 2>/dev/null; }
major() { echo "$((10#${1%%.*}))"; }
is_newer() {   # is $1 newer than $2?
  local a b i
  IFS=. read -r -a a <<< "$1"; IFS=. read -r -a b <<< "$2"
  for i in 0 1 2; do
    [ "$((10#${a[$i]}))" -eq "$((10#${b[$i]}))" ] || { [ "$((10#${a[$i]}))" -gt "$((10#${b[$i]}))" ]; return; }
  done
  return 1
}

# The running images get a second name, since the new ones take over theirs
second() { echo "${1%:*}:before"; }
keep_images() { local i; for i in $IMAGES; do docker tag "$i" "$(second "$i")" || return 1; done; }
put_images_back() {
  local i
  for i in $IMAGES; do ! docker image inspect "$(second "$i")" >/dev/null 2>&1 || docker tag "$(second "$i")" "$i" || return 1; done
}
drop_second_names() {
  local i
  for i in $IMAGES; do ! docker image inspect "$(second "$i")" >/dev/null 2>&1 || docker image rm "$(second "$i")" >/dev/null || return 1; done
}

# Everything in data/ except what's big and can be made again, or has copies already. It has secrets in it, so the
# copies are as private as the originals. Links are copied as links: the container could have made them.
copy_data() {
  local copy file
  copy="updates/before/$FROM-$(date +%Y%m%d-%H%M%S)"
  mkdir -p updates/before && mkdir -m 700 "$copy" || return 1
  for file in data/* data/.[!.]*; do
    [ -e "$file" ] || [ -L "$file" ] || continue
    case "${file#data/}" in saves|thumbs|photos|backups|no-prints|.*.tmp) continue ;; esac
    cp -RPp "$file" "$copy/" || return 1
  done
}
drop_old_copies() { ls -1t updates/before | tail -n +4 | while read -r name; do rm -rf "updates/before/$name"; done; }

# Files the release adds, NUL after each
added() { git diff --name-only --no-renames --diff-filter=A -z "$OLD" "$NEW"; }
in_the_way() {
  local file
  while IFS= read -r -d '' file; do if [ -e "$file" ] || [ -L "$file" ]; then echo "in the way: $file"; return 0; fi; done < <(added)
  return 1
}

# ── an update ──

# Ends it before anything was switched: printshop never stopped
give_up() { put_images_back; drop_second_names; finish "$1" "$2"; }

update() {
  local newest prints more=()
  # Raw output of this update and the four before it
  [ ! -f updates/update.log ] || awk '/^=== /{n++} {line[NR]=$0; at[NR]=n} END{for(i=1;i<=NR;i++) if(at[i]>n-4) print line[i]}' updates/update.log | put updates/update.log
  exec >> updates/update.log 2>&1
  echo "=== $(date '+%Y-%m-%d %H:%M:%S') to $TO"
  if command -v caffeinate >/dev/null; then caffeinate -i -w $$ & fi

  FROM="$(version_in .)"; OLD="$(git rev-parse --verify 'HEAD^{commit}')"
  step checking
  docker_runs || { finish refused no-docker; return; }
  newest="$(curl -fsS -m 20 --proto '=https' -o /dev/null -w '%{redirect_url}' "$RELEASES/latest")" || { finish refused offline; return; }
  newest="${newest#"$RELEASES/tag/v"}"
  [[ "$newest" =~ ^$NUMBER$ ]] || { finish refused withdrawn; return; }
  if [ "$newest" != "$TO" ]; then
    if is_newer "$newest" "$TO"; then finish refused not-newest; else finish refused withdrawn; fi
    return
  fi
  if [ -z "$FROM" ] || [ "$(git rev-parse -q --verify "refs/tags/v$FROM^{commit}")" != "$OLD" ]; then finish refused not-a-release; return; fi
  is_newer "$TO" "$FROM" || { finish refused not-a-successor; return; }
  [ "$(major "$TO")" -eq "$(major "$FROM")" ] || { finish refused big; return; }
  [ -z "$(git status --porcelain --untracked-files=no)" ] || { git status --short --untracked-files=no; finish refused changed-by-hand; return; }

  step downloading
  [ "$(git rev-parse --is-shallow-repository)" != true ] || more=(--unshallow)
  within 900 download ${more[@]+"${more[@]}"} "$SOURCE" "refs/tags/v$TO:refs/tags/v$TO" || { finish failed download; return; }
  NEW="$(git rev-parse -q --verify "refs/tags/v$TO^{commit}")" || { finish failed download; return; }
  git merge-base --is-ancestor "$OLD" "$NEW" || { finish refused not-a-successor; return; }
  if in_the_way; then finish refused changed-by-hand; return; fi
  rm -rf updates/next; mkdir updates/next && git archive "$NEW" | tar -x -C updates/next || { finish failed download; return; }
  [ -s updates/next/app/dist/index.html ] && [ "$(version_in updates/next)" = "$TO" ] || { finish failed download; return; }

  IMAGES="$(docker compose config --images | sort -u | tr '\n' ' ')"
  drop_second_names || { finish failed build; return; }   # left from another time
  step preparing
  keep_images || { give_up failed build; return; }
  within 1800 docker compose --env-file .env -f updates/next/compose.yaml build || { give_up failed build; return; }
  # Docker says so if the folder isn't there. Written as compose.yaml has it, quotes and all.
  prints="$(sed -n 's/^PRINTS_DIR="\(.*\)"$/\1/p' .env)"
  if [ -n "$prints" ]; then
    within 60 docker run --rm --network none --read-only --cap-drop ALL \
      --mount "type=bind,\"source=${prints//\"/\"\"}\",target=/prints,readonly" "$(second printshop:local)" true ||
      { give_up failed no-projects-folder; return; }
  fi

  step switching
  within 90 docker compose stop printshop && copy_data || { go_back switch; return; }
  git merge -q --ff-only "$NEW" || { go_back switch; return; }
  sync

  step starting
  within 300 bash ./setup.sh --update || { go_back no-start; return; }

  step installed
  clean_up
}

clean_up() { drop_second_names; drop_old_copies; finish installed; }

# ── going back ──

# The files as they were. They hadn't been changed by hand, so nothing of the owner's is lost. A switch that was cut
# off can leave some files of each version, which is why this doesn't look at what's there.
put_files_back() {
  local name file
  for name in index HEAD "$(git symbolic-ref -q HEAD)"; do rm -f "$(git rev-parse --git-path "$name").lock"; done
  git reset -q --hard "$OLD" || return 1
  while IFS= read -r -d '' file; do rm -f "$file"; done < <(added)
}

# Can be done again from the start if it's cut off too
go_back() {
  step going-back "$1"
  until docker_runs; do sleep 5; done
  if put_files_back && put_images_back && within 300 bash ./setup.sh --update; then
    drop_second_names; drop_old_copies
    finish put-back "$REASON"
  else
    finish stuck "$REASON"
  fi
}

# Looks at what an update that was cut off had got to
pick_up() {
  echo "   finishing an update that was cut off"
  exec 3>&1 >> updates/update.log 2>&1
  ID="$(noted id)" FROM="$(noted from)" TO="$(noted to)" OLD="$(noted old)" NEW="$(noted new)" IMAGES="$(noted images)"
  STEP="$(noted step)" REASON="$(noted reason)"
  echo "--- cut off while $STEP"
  case "$STEP" in
    checking|downloading) finish failed cut-off ;;
    preparing) until docker_runs; do sleep 5; done; give_up failed cut-off ;;
    installed) until docker_runs; do sleep 5; done; clean_up ;;
    *) go_back "${REASON:-cut-off}" ;;
  esac
  exec 1>&3 2>&3 3>&-
}

# ── the request ──

# Sets ID and TO, if there's a request worth answering. It's taken out of the container's reach before it's looked at.
read_request() {
  local id="" to="" size=0
  rm -rf updates/request
  mv updates/ask/request updates/request 2>/dev/null || return 1
  if [ -f updates/request ] && [ ! -L updates/request ] && [ -z "$(find updates/request -mmin +1)" ]; then
    size="$(($(wc -c < updates/request)))"
    [ "$size" -gt 100 ] || { IFS= read -r id; IFS= read -r to; } < updates/request
  fi
  rm -rf updates/request
  # Exactly two lines, and nothing that doesn't show
  if [ "$size" -eq "$((${#id} + ${#to} + 2))" ] && [[ "$id" =~ ^[0-9a-f]{8}$ ]] && [[ "$to" =~ ^(test|$NUMBER)$ ]]; then ID="$id" TO="$to"
  else sleep 1; return 1; fi
}

main() {
  cd "$(dirname "$0")" && [ -d updates/ask ] && [ -d updates/status ] || exit 0
  exec < /dev/null
  if [ "${1:-}" = --wait ]; then
    take_turn || { echo "   waiting for an update that's running"; until take_turn; do sleep 2; done; }
  else
    take_turn || { sleep 1; exit 0; }
  fi
  trap 'stop_child; rm -f updates/lock' EXIT
  trap 'exit 143' TERM INT HUP
  [ ! -f updates/journal ] || pick_up
  [ "${1:-}" != --wait ] || exit 0
  read_request || exit 0
  if [ "$TO" = test ]; then   # setup.sh asks whether this works
    if docker_runs; then echo "$ID ok"; else echo "$ID no-docker"; fi | put updates/status/test
  else
    update
  fi
}

# On one line, so all of this has been read before an update replaces it
main "$@"; exit
