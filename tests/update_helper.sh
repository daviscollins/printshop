#!/bin/bash
# Tests update.sh, and what setup.sh has to do with updates, on throwaway copies: tests/update_helper.sh [case...]
# Docker, GitHub, launchd and everything else outside the copy are stand-ins, so the real printshop isn't touched.
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"; SELF="$HERE/update_helper.sh"; CODE="$(dirname "$HERE")"

# ── the project, with four releases ──

make_source() {
  mkdir -p "$ROOT/source" "$ROOT/bin"; cd "$ROOT/source" || exit 1
  git init -q -b main; git config user.name test; git config user.email test@example.com
  mkdir -p server net app/dist/assets; printf '/data/\n/updates/\n.env\n' > .gitignore
  cp "$CODE/compose.yaml" .; echo FROM scratch > server/Dockerfile; echo FROM scratch > net/Dockerfile
  for script in setup.sh update.sh; do
    # Only the stand-ins and the system's own tools: never the real docker
    sed -e 's|^export PATH=.*|export PATH="$W/bin:/usr/bin:/bin:/usr/sbin:/sbin"|' -e 's/it_starts 120/it_starts 2/' "$CODE/$script" > "$script"
    [ "$(grep -c '^export PATH="$W/bin' "$script")" = 1 ] || { echo "couldn't keep the real docker out of $script"; exit 1; }
    chmod +x "$script"
  done
  for version in 1.0.0 1.0.1 1.1.0 2.0.0; do release "$version"; done
  git checkout -q -b other v1.0.0; release 1.2.0; git checkout -q main   # doesn't follow from 1.0.1
  stand_ins
}
release() {
  rm -f app/dist/assets/*; echo "$1" | tee app/server.py > "app/dist/assets/page-$1.js"; echo "$1" > "app/only-$1.py"
  echo "<script src=\"/assets/page-$1.js\"></script>" > app/dist/index.html
  printf '{"version":"%s","release":true}' "$1" > app/dist/version.json
  git add -A; git commit -qm "$1"; git tag -a "v$1" -m "$1"
}

# Each keeps what it knows in $W, the folder of the case. `cut` stops everything at once, as a power cut would.
stand_ins() {
  cat > "$ROOT/bin/powercut" <<'S'
#!/bin/bash
[ "$(cat "$W/cut" 2>/dev/null)" = "$1" ] || exit 0
[ -z "${2:-}" ] || eval "$2"
rm "$W/cut"; touch "$W/was-cut"; helper="$(cat "$W/pid")"; pids=""; p=$PPID
while [ "$p" -gt 1 ] && [ "$p" != "$helper" ]; do pids="$p $pids"; p="$(ps -o ppid= -p "$p" | tr -d ' ')"; done
kill -9 "$helper" $pids
S
  cat > "$ROOT/bin/docker" <<'S'
#!/bin/bash
echo "docker $*" >> "$W/calls"; I="$W/images"; mkdir -p "$I"
name() { echo "$I/${1/:/_}"; }
[ "$1" = info ] || [ ! -e "$W/docker-down" ] || exit 1
case "$*" in
  info) [ ! -e "$W/docker-down" ] ;;
  "tag "*) "$W/bin/powercut" tag; cp "$(name "$2")" "$(name "$3")" ;;
  "image inspect "*) [ -e "$(name "$3")" ] ;;
  "image rm "*) "$W/bin/powercut" "rm"; rm "$(name "$3")" ;;
  "run "*) echo "$*" | grep -q printshop:before && [ ! -e "$W/no-projects" ] ;;
  "compose config --images") printf 'printshop:local\nprintshop-net:local\n' ;;
  "compose build --quiet") for i in printshop printshop-net; do cat app/server.py > "$(name $i:local)"; done ;;
  "compose --env-file .env -f updates/next/compose.yaml build")
    cat updates/next/app/server.py > "$(name printshop:local)"; "$W/bin/powercut" build
    [ ! -e "$W/no-build" ] || exit 1
    cat updates/next/app/server.py > "$(name printshop-net:local)" ;;
  "compose stop printshop") "$W/bin/powercut" stop; rm -f "$W/running"
    [ ! -e "$W/owner-types" ] || echo mine >> data/library.json ;;
  "compose up "*) "$W/bin/powercut" up; cat app/server.py "$(name printshop:local)" "$(name printshop-net:local)" > "$W/running"
    [ ! -e "$W/writes" ] || echo new >> data/library.json
    ! grep -qxF "$(cat app/server.py)" "$W/broken" 2>/dev/null || echo broken > "$W/running" ;;
  "compose logs "*|"compose exec "*) ;;
  *) echo "docker: unexpected: $*" | tee -a "$W/surprises"; exit 1 ;;
esac
S
  cat > "$ROOT/bin/curl" <<'S'
#!/bin/bash
for url; do :; done
case "$url" in
  */latest) "$W/bin/powercut" latest; [ ! -e "$W/offline" ] || exit 6; echo "${url%/latest}$(cat "$W/latest")" ;;
  http://127.0.0.1:8098/*) [ -e "$W/running" ] && ! grep -qx broken "$W/running" || exit 7
    case "${url#*8098}" in /api/ping) ;; /) cat app/dist/index.html ;; *) [ -e "app/dist${url#*8098}" ] ;; esac ;;
  *) echo "curl: unexpected: $*" >> "$W/surprises"; exit 1 ;;
esac
S
  # A merge that's cut off leaves some files of each version, and its lock
  cat > "$ROOT/bin/git" <<'S'
#!/bin/bash
halfway='git() { /usr/bin/git "$@"; }; git show v1.1.0:app/server.py > app/server.py; git show v1.1.0:app/only-1.1.0.py > app/only-1.1.0.py; touch .git/index.lock .git/HEAD.lock'
case " $* " in
  *" fetch "*) "$W/bin/powercut" fetch; [ ! -e "$W/no-download" ] || exit 128 ;;
  *" merge "*) "$W/bin/powercut" merge "$halfway"; [ ! -e "$W/no-merge" ] || exit 1 ;;
  *" reset "*) "$W/bin/powercut" reset "$halfway" ;;
esac
exec /usr/bin/git "$@"
S
  cat > "$ROOT/bin/launchctl" <<'S'
#!/bin/bash
echo "launchctl $*" >> "$W/calls"
case "$*" in
  "bootstrap "*printshop-update.plist) [ ! -e "$W/no-watching" ] || exit 0
    (for _ in $(seq 60); do [ ! -e "$W/shop/updates/ask/request" ] || bash "$W/shop/update.sh"; sleep 0.2; done) > /dev/null 2>&1 & ;;
esac
S
  for name in caddy sudo dscacheutil killall systemctl loginctl; do
    printf '#!/bin/bash\necho "%s $*" >> "$W/calls"\n' "$name" > "$ROOT/bin/$name"
  done
  printf '#!/bin/bash\nif [ $# = 0 ]; then cat "$W/uname" 2>/dev/null || echo Darwin; else /usr/bin/uname "$@"; fi\n' > "$ROOT/bin/uname"
  printf '#!/bin/bash\n' | tee "$ROOT/bin/caffeinate" > "$ROOT/bin/sync"
  chmod +x "$ROOT"/bin/*
}

# ── what the cases use ──

install() {   # printshop $1, running
  git clone -q "$ROOT/source" "$W/shop" 2>/dev/null; cd "$W/shop" || exit 1
  git reset -q --hard "v${1:-1.0.1}"; git tag -d v1.1.0 v1.2.0 v2.0.0 > /dev/null
  mkdir -p updates/ask updates/status data/saves "$W/prints"; chmod 700 updates data
  echo '["spool"]' > data/library.json; echo secret > data/auth.json; chmod 600 data/auth.json; echo big > data/saves/a.3mf
  ln -s "$W/outside" data/link; echo untouched > "$W/outside"
  printf 'PRINTS_DIR="%s"\nPUBLIC_HOST=shop.example.com\nUPDATES=1\n' "$W/prints" > .env
  echo /tag/v1.1.0 > "$W/latest"
  docker compose build --quiet; docker compose up -d
  cp .env "$W/env"; cp -RPp data "$W/data"; : > "$W/calls"
}
ask() { printf '%s\n%s\n' "${2:-3f9a01bc}" "$1" > updates/ask/request; helper; }
helper() { bash ./update.sh "$@" > "$W/said" 2>&1 & echo $! > "$W/pid"; wait $! 2>/dev/null; }

FAILED=""
fail() { echo "  $1"; FAILED=1; }
is() { [ "$2" = "$3" ] || fail "$1: \"$2\", not \"$3\""; }
ended() { is "ended" "$(sed -E 's/.*"step": "([^"]*)", "reason": "([^"]*)".*/\1 \2/' updates/status/update.json)" "$1"; }
# The files, the images and what's running are all of this version, and nothing is left behind
whole() {
  is commit "$(git rev-parse HEAD)" "$(git rev-parse "v$1^{commit}")"
  is "changed files" "$(git status --porcelain)" ""
  is branch "$(git symbolic-ref --short HEAD)" main
  is running "$(tr '\n' ' ' < "$W/running")" "$1 $1 $1 "
  is images "$(cd "$W/images" && grep . ./* | tr '\n' ' ')" "./printshop-net_local:$1 ./printshop_local:$1 "
  is "left in updates/" "$(cd updates && ls -A | grep -vxE 'ask|status|update.log|before' | tr '\n' ' ')" ""
  is requests "$(ls -A updates/ask)" ""
  is .env "$(cat .env)" "$(cat "$W/env")"
  [ ! -e "$W/surprises" ] || fail "$(cat "$W/surprises")"
}
same_data() { diff -r "$W/data" data > "$W/diff" 2>&1 || fail "data changed: $(cat "$W/diff")"; }
never_stopped() { ! grep -qE 'compose (stop|up)' "$W/calls" || fail "printshop was stopped"; }
refused() { ended "$1"; whole "${2:-1.0.1}"; same_data; never_stopped; }

# ── cases ──

case_ordinary() {
  install; ask 1.1.0; ended "installed "; whole 1.1.0; same_data
  is answer "$(grep -cE '^\{"id": "3f9a01bc", "from": "1.0.1", "to": "1.1.0", "step": "installed", "reason": "", "at": [0-9]+\}$' updates/status/update.json)" 1
  local copy; copy="$(echo updates/before/1.0.1-*)"
  is "copied aside" "$(ls -A "$copy" | tr '\n' ' ')" "auth.json library.json link "
  is "the link" "$(readlink "$copy/link")" "$W/outside"
  is private "$(ls -ld "$copy" "$copy/auth.json" | cut -c1-10 | tr '\n' ' ')" "drwx------ -rw------- "
  grep -q secret updates/status/* && fail "a secret in the status"
  git pull -q --ff-only origin main; is "after git pull by hand" "$(cat app/server.py)" 2.0.0
}
case_shallow() {
  install; rm -rf .git; git clone -q --bare "$ROOT/source" "$W/bare"; git clone -q --depth 1 -b v1.0.1 "file://$W/bare" "$W/two" 2>/dev/null
  mv "$W/two/.git" .git; git checkout -q -b main; ask 1.1.0; ended "installed "; whole 1.1.0
}
case_old_copies() {
  install; mkdir -p updates/before; for n in 1 2 3 4; do mkdir "updates/before/1.0.0-$n"; touch -t "2701010${n}00" "updates/before/1.0.0-$n"; done
  touch -t 202601010000 updates/before/*; ask 1.1.0; ended "installed "; is copies "$(ls updates/before | wc -l | tr -d ' ')" 3
  is "the new one" "$(ls -d updates/before/1.0.1-* | wc -l | tr -d ' ')" 1
}
case_bad_requests() {
  install; echo mine > "$W/target"
  local bad
  for bad in "3f9a01bc\n1.1.0; rm -rf x\n" "3f9a01bc\n../1.1.0\n" "3f9a01bc\n1.1.0\n1.1.0\n" "3f9a01bc\n1.1.0" "3F9A01BC\n1.1.0\n" \
    "3f9a01b\n1.1.0\n" "3f9a01bc\nv1.1.0\n" "3f9a01bc\n\$1.1.0\n" "3f9a01bc/1.1.0/" "3f9a01bc\n1.1.0000000\n" "3f9a01bc\n1.1.0-test.1\n" "" "$(printf 'x%.0s' $(seq 200))"; do
    printf "$bad" > updates/ask/request; helper
    [ ! -e updates/status/update.json ] || fail "answered: $bad"; [ ! -e updates/ask/request ] || fail "still there: $bad"
  done
  printf '3f9a01bc\n1.1.0\n' > "$W/linked"; ln -s "$W/linked" updates/ask/request; helper
  mkdir -p updates/ask/request/x; helper; mkfifo updates/ask/request; helper
  printf '3f9a01bc\n1.1.0\n' > updates/ask/request; touch -t 202601010000 updates/ask/request; helper   # from long ago
  [ ! -e updates/status/update.json ] || fail "answered a link, a folder, a pipe or an old one"
  [ -e "$W/linked" ] || fail "followed the link"; whole 1.0.1; same_data; never_stopped
}
case_test_request() {
  install; ask test 0a0b0c0d; is answer "$(cat updates/status/test)" "0a0b0c0d ok"
  touch "$W/docker-down"; ask test 0a0b0c0e; is answer "$(cat updates/status/test)" "0a0b0c0e no-docker"; never_stopped
}
case_one_at_a_time() {
  install; bash -c 'sleep 5; : setup.sh' & ln -s $! updates/lock; ask 1.1.0
  [ ! -e updates/status/update.json ] || fail "two at once"; kill $! 2>/dev/null; wait 2>/dev/null
  helper; ended "installed "; whole 1.1.0   # the lock was left behind by one that's gone
}
case_offline() { install; touch "$W/offline"; ask 1.1.0; refused "refused offline"; }
case_withdrawn() { install; echo /tag/v1.0.1 > "$W/latest"; ask 1.1.0; refused "refused withdrawn"; echo "" > "$W/latest"; ask 1.1.0; refused "refused withdrawn"; }
case_not_newest() { install; echo /tag/v1.10.0 > "$W/latest"; ask 1.9.0; refused "refused not-newest"; }
case_big() { install; echo /tag/v2.0.0 > "$W/latest"; ask 2.0.0; refused "refused big"; }
case_older() { install 1.1.0; git tag v1.1.0 2>/dev/null; echo /tag/v1.0.1 > "$W/latest"; ask 1.0.1; refused "refused not-a-successor" 1.1.0; }
case_not_a_successor() { install; echo /tag/v1.2.0 > "$W/latest"; ask 1.2.0; refused "refused not-a-successor"; }
case_not_a_release() {
  install; git -c user.name=me -c user.email=me@example.com commit -q --allow-empty -m mine; ask 1.1.0; ended "refused not-a-release"; never_stopped; same_data
}
case_changed_by_hand() {
  install; echo mine >> app/server.py; ask 1.1.0; ended "refused changed-by-hand"; is "my change" "$(tail -1 app/server.py)" mine; never_stopped
  git checkout -q app/server.py; echo mine > app/only-1.1.0.py; ask 1.1.0; ended "refused changed-by-hand"; is "my file" "$(cat app/only-1.1.0.py)" mine
  rm app/only-1.1.0.py; whole 1.0.1; same_data
}
case_no_docker() { install; touch "$W/docker-down"; ask 1.1.0; rm "$W/docker-down"; refused "refused no-docker"; }
case_download() { install; touch "$W/no-download"; ask 1.1.0; refused "failed download"; rm "$W/no-download"; ask 1.1.0; ended "installed "; whole 1.1.0; }
case_build() { install; touch "$W/no-build"; ask 1.1.0; refused "failed build"; }
case_no_projects_folder() { install; touch "$W/no-projects"; ask 1.1.0; refused "failed no-projects-folder"; }
case_switch() { install; touch "$W/no-merge"; ask 1.1.0; ended "put-back switch"; whole 1.0.1; same_data; }
case_no_start() {
  install; echo 1.1.0 > "$W/broken"; touch "$W/owner-types"; ask 1.1.0; ended "put-back no-start"; whole 1.0.1
  is "what changed meanwhile" "$(tail -1 data/library.json)" mine; is "the copy" "$(cat updates/before/*/library.json | tail -1)" mine
}
case_stuck() {
  install; printf '1.1.0\n1.0.1\n' > "$W/broken"; ask 1.1.0; ended "stuck no-start"; is commit "$(git describe)" v1.0.1
}
# Cut off at each point, then started again as when the computer comes back
cut_at() { install; echo "$1" > "$W/cut"; ask 1.1.0; [ -e "$W/was-cut" ] || fail "never got to $1"; helper; ended "$2"; whole "$3"; same_data; }
case_cut_checking() { cut_at latest "failed cut-off" 1.0.1; never_stopped; }
case_cut_downloading() { cut_at fetch "failed cut-off" 1.0.1; never_stopped; }
case_cut_tagging() { cut_at tag "failed cut-off" 1.0.1; never_stopped; }
case_cut_building() { cut_at build "failed cut-off" 1.0.1; never_stopped; }
case_cut_stopping() { cut_at stop "put-back cut-off" 1.0.1; }
case_cut_switching() { cut_at merge "put-back cut-off" 1.0.1; }
case_cut_starting() { cut_at up "put-back cut-off" 1.0.1; }
case_cut_cleaning() { cut_at "rm" "installed " 1.1.0; }
case_cut_going_back() { install; echo 1.1.0 > "$W/broken"; echo reset > "$W/cut"; ask 1.1.0; [ -e "$W/was-cut" ] || fail "never cut"; helper; ended "put-back no-start"; whole 1.0.1; same_data; }
case_cut_then_no_docker() {
  install; echo up > "$W/cut"; ask 1.1.0; touch "$W/docker-down"; (sleep 3; rm "$W/docker-down") & helper; ended "put-back cut-off"; whole 1.0.1; same_data
}
case_ended_by_the_system() {   # signing out, for example
  install; echo sleep > "$W/slow"; sed -i.bak 's/^    cat updates\/next\/app\/server.py > "$(name printshop:local)";/    [ ! -e "$W\/slow" ] || sleep 30;&/' "$W/bin/docker" 2>/dev/null
  printf '3f9a01bc\n1.1.0\n' > updates/ask/request; bash ./update.sh & local pid=$!; for _ in $(seq 100); do grep -qs preparing updates/journal && break; sleep 0.1; done
  sleep 0.5; kill "$pid"; wait "$pid" 2>/dev/null; [ ! -L updates/lock ] || fail "left its lock"; rm "$W/slow"; helper; refused "failed cut-off"
}

setup() { HOME="$W/home" CADDYFILE="$W/Caddyfile" env "$@" bash ./setup.sh > "$W/said" 2>&1 < /dev/null; }
ready_for_setup() { install; mkdir -p "$W/home/Library/LaunchAgents"; printf 'http://printshop.local\nshop.example.com\n' > "$W/Caddyfile"; }
case_setup_yes_and_no() {
  ready_for_setup; local agent="$W/home/Library/LaunchAgents/local.printshop-update.plist"
  setup UPDATES=1; grep -qx '   on' "$W/said" || fail "no answer: $(tail -8 "$W/said")"; ! command -v plutil > /dev/null || plutil -lint -s "$agent" || fail "a bad plist"
  is kept "$(grep UPDATES .env)" UPDATES=1; [ ! -e updates/lock ] || fail "left its lock"
  setup A=b; is "kept the next time" "$(grep UPDATES .env)" UPDATES=1; [ -e "$agent" ] || fail "gone"
  setup UPDATES=0; is off "$(grep UPDATES .env)" UPDATES=0; [ ! -e "$agent" ] || fail "still there"
  setup UPDATES=maybe && fail "took maybe"; [ ! -e "$W/surprises" ] || fail "$(cat "$W/surprises")"
}
case_setup_without_an_answer() {
  ready_for_setup; sed -i.bak /UPDATES/d .env; setup A=b; is unasked "$(grep UPDATES .env)" "UPDATES="; [ ! -e "$W/home/Library/LaunchAgents/local.printshop-update.plist" ] || fail "turned on"
}
case_setup_asks_once() {
  ready_for_setup; sed -i.bak /UPDATES/d .env; echo '{}' > data/settings.json
  HOME="$W/home" CADDYFILE="$W/Caddyfile" /usr/bin/env python3 - > "$W/said" 2>&1 <<'P'
import os, pty
def run(answer):
    pid, screen = pty.fork()
    if not pid: os.execvp("bash", ["bash", "./setup.sh"])
    os.write(screen, answer); seen = b""
    try:
        while part := os.read(screen, 1000): seen += part
    except OSError: pass
    os.waitpid(pid, 0); return seen.count(b"Allow that?")
print(run(b"y\n"), run(b"n\n"))
P
  is "asked" "$(cat "$W/said")" "1 0"; is answer "$(grep UPDATES .env)" UPDATES=1
}
case_setup_no_answer_from_helper() { ready_for_setup; touch "$W/no-watching"; setup UPDATES=1; grep -q "doesn't answer" "$W/said" || fail "$(tail -5 "$W/said")"; is requests "$(ls -A updates/ask)" ""; }
case_setup_on_linux() {
  ready_for_setup; echo Linux > "$W/uname"; touch "$W/no-watching"; mkdir -p "$W/50% \"off\" \$HOME"; mv "$W/shop" "$W/50% \"off\" \$HOME/shop"; cd "$W/50% \"off\" \$HOME/shop" || exit
  setup UPDATES=1; local units="$W/home/.config/systemd/user"
  is start "$(grep ExecStart "$units/printshop-update.service")" "ExecStart=/bin/bash \"$W/50%% \\\"off\\\" \$\$HOME/shop/update.sh\""
  is watch "$(grep PathExists "$units/printshop-update.path")" "PathExists=$W/50%% \"off\" \$HOME/shop/updates/ask/request"
  grep -q "loginctl enable-linger $(id -un)" "$W/calls" || fail "no lingering"
  setup UPDATES=0; is "left behind" "$(ls "$units")" ""
}
case_setup_talks_about_this_computer() {
  ready_for_setup; setup UPDATES=0 PUBLIC_HOST= PRINTS=; is "end on a Mac" "$(tail -1 "$W/said")" "Open http://printshop.local"; grep -q "iCloud" "$W/said" || fail "no iCloud on a Mac"
  echo Linux > "$W/uname"; setup UPDATES=0 PUBLIC_HOST= PRINTS=; is end "$(tail -1 "$W/said")" "Open http://localhost:8098 on this computer"
  ! grep -iE "mac|icloud|orbstack|printshop\.local" "$W/said" || fail "talks about a Mac"
  setup PRINTS="$W/prints"; grep -qx "2. Projects folder" "$W/said" || fail "steps: $(cat "$W/said")"
  setup PUBLIC_HOST=shop.example.com; grep -q "header X-Printshop-Public to 1" "$W/said" || fail "nothing about the web address"
}
case_setup_finishes_one_that_was_cut_off() {
  ready_for_setup; echo up > "$W/cut"; ask 1.1.0; setup UPDATES=0; ended "put-back cut-off"; is commit "$(git describe)" v1.0.1; is running "$(tr '\n' ' ' < "$W/running")" "1.0.1 1.0.1 1.0.1 "
}
case_setup_after_stuck() { ready_for_setup; printf '1.1.0\n1.0.1\n' > "$W/broken"; ask 1.1.0; rm "$W/broken"; setup UPDATES=0; grep -q "couldn't be undone" "$W/said" || fail "doesn't say so"; }

# ── running them ──

if [ "${1:-}" = --one ]; then
  W="$ROOT/$2"; export W; mkdir -p "$W"; cp -R "$ROOT/bin" "$W/bin"
  export PATH="$W/bin:/usr/bin:/bin:/usr/sbin:/sbin" UPDATE_SOURCE="$ROOT/source" UPDATE_RELEASES=https://example.com/releases
  export DOCKER_HOST=unix:///nowhere GIT_CONFIG_GLOBAL=/dev/null   # should the real docker be reached after all
  "case_$2" > "$W/result" 2>&1
  if [ -n "$FAILED" ]; then echo "FAIL $2"; cat "$W/result"; [ ! -f updates/update.log ] || sed 's/^/    /' updates/update.log | tail -30; exit 1; fi
  echo "ok   $2"; exit
fi
ROOT="$(cd "$(mktemp -d)" && pwd -P)"; export ROOT; trap 'rm -rf "$ROOT"' EXIT
(make_source) || exit 1
[ $# -gt 0 ] || set -- $(sed -nE 's/^case_([a-z_]+)\(\).*/\1/p' "$SELF")
if printf '%s\n' "$@" | xargs -P 8 -n 1 "$SELF" --one; then echo "All $# passed"; else echo "Some failed"; exit 1; fi
