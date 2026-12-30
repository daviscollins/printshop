#!/bin/bash
# Runs in a container of compare/update/computer.Dockerfile, started by test.sh: computer.sh <what happens>
set -euo pipefail
SHOP=/home/pat/printshop NEW=/home/pat/new
say() { echo "[$((SECONDS / 60))m$(printf %02d $((SECONDS % 60)))] $*"; }
stop() { say "✗ $*"; [ ! -f /tmp/said ] || tail -30 /tmp/said; exit 1; }

mkdir -p /sys/fs/cgroup/init; xargs -rn1 < /sys/fs/cgroup/cgroup.procs > /sys/fs/cgroup/init/cgroup.procs 2> /dev/null || true
sed 's/ / +/g; s/^/+/' < /sys/fs/cgroup/cgroup.controllers > /sys/fs/cgroup/cgroup.subtree_control 2> /dev/null || true
dockerd > /var/log/docker 2>&1 &
for _ in $(seq 60); do docker info > /dev/null 2>&1 && break; sleep 0.5; done
docker load -qi /given/images > /dev/null
docker tag printshop-trial-test:python printshop:local; docker tag printshop-trial-test:net printshop-net:local
[ "$1" = doesnt-start ] || docker tag printshop-trial-test:rust printshop-trial:local
# A server that stops at once
[ "$1" != doesnt-start ] || printf 'FROM printshop-net:local\nRUN printf "#!/bin/sh\\nexit 1\\n" > /bin/printshop && chmod +x /bin/printshop\n' | docker build -q -t printshop-trial:local - > /dev/null
# Containers get no further than this computer
iptables -I DOCKER-USER -i br-+ ! -o br-+ -j DROP

# ── the made-up household ──

ADDRESS="$(hostname -i | cut -d' ' -f1)"
cp -R /given/owner "$SHOP"; cp -R /given/new "$NEW"
in_python() { docker run --rm --network none -v "$NEW:/src:ro" -v /home/pat:/home/pat "$@"; }
in_python printshop:local python -B /src/compare/site/household.py /home/pat/household
in_python -i printshop:local python -B - "$ADDRESS" <<'P'
import json, sys
from pathlib import Path
sys.path.insert(0, "/src/compare")
from stand_ins.printer import make_certificate
data = Path("/home/pat/household/data")
saved = json.loads((data / "printer.json").read_text()) | {"ip": sys.argv[1], "more": []}
(data / "printer.json").write_text(json.dumps(saved))
make_certificate(Path("/home/pat"), "P2S")
P
mv /home/pat/household/data "$SHOP/data"; mv /home/pat/household/prints /home/pat/prints
echo '{"secret": "of the owner"}' > "$SHOP/data/a-secret.json"
mkdir -p "$SHOP/app/dist/assets"; echo '<script src="/assets/page.js"></script>' > "$SHOP/app/dist/index.html"; touch "$SHOP/app/dist/assets/page.js"
mkdir -p "$SHOP/updates/ask" "$SHOP/updates/status"   # as setup.sh does
chown -R pat:pat /home/pat; chmod 700 "$SHOP/data"
printf 'PUID=%s\nPGID=%s\nTZ=America/New_York\nPRINTS_ON=1\nPRINTS_DIR="/home/pat/prints"\nPUBLIC_HOST=shop.example.test\n' "$(id -u pat)" "$(id -g pat)" > "$SHOP/.env"
printer() { # printer [one]
  docker run -d --name made-up-printer --network host -v "$NEW:/src:ro" -v /home/pat/P2S.pem:/P2S.pem:ro \
    printshop:local python -B /src/compare/trial/printer.py "$ADDRESS" /P2S.pem "$@" > /dev/null
}
pat() { sudo -u pat env HOME=/home/pat "$@"; }
# On Linux the page is only reachable from this computer itself, so what watches is on it
cat > /tmp/also.yaml <<'Y'
services: {watcher: {network_mode: host}}
Y
trial() { pat env TRIAL_OWNER="$SHOP" TRIAL_IS_BUILT=1 TRIAL_ALSO=/tmp/also.yaml TRIAL_WAIT="${WAIT:-12}" TZ=America/New_York \
  PYTHON_PAGE=http://127.0.0.1:8093 RUST_PAGE=http://127.0.0.1:8098 "$NEW/trial.sh" "$@" > /tmp/said 2>&1; }
state() { curl -s -m 5 http://localhost:"$1"/api/state; }
runs() { [ "$(docker inspect printshop --format '{{index .Config.Cmd 0}}')" = "$1" ] || stop "the owner's printshop doesn't have the $1 server"; }
online() { for _ in $(seq 40); do ! state "$1" | grep -q '"status": *"online"' || return 0; sleep 0.5; done; stop "port $1 doesn't have the printer"; }
settings_of() {   # in any order, since Docker's changes
  docker inspect printshop --format '{{range .HostConfig.Binds}}{{println .}}{{end}}{{range .Config.Env}}{{println .}}{{end}}{{.HostConfig.ReadonlyRootfs}} {{.HostConfig.CapDrop}} {{.HostConfig.SecurityOpt}} {{.HostConfig.Tmpfs}} {{.Config.User}} {{.HostConfig.RestartPolicy}} {{.HostConfig.NetworkMode}}' \
    | grep -vE '^(PATH|PYTHON|GPG|LANG)' | sort
}
nothing_left() {
  [ ! -e "$NEW/trial" ] || stop "the copy is still there"
  [ "$(docker ps -a --format '{{.Names}}' | sort | xargs)" = "made-up-printer printshop printshop-net" ] || stop "containers are left: $(docker ps -a --format '{{.Names}}' | xargs)"
  ! docker image inspect printshop-trial:local > /dev/null 2>&1 || stop "the trial's image is left"
}
prints() { (cd /home/pat/prints && find . -type f -exec cksum {} + | sort -k3); }
set_price() { curl -sf -H 'Content-Type: application/json' -H 'X-Printshop: 1' -d "{\"kg_price\": $1}" http://localhost:8098/api/settings > /dev/null; }
price() { state 8098 | python3 -c 'import json, sys; print(json.load(sys.stdin)["settings"]["kg_price"])'; }

[ "$1" = one-only ] && printer one || printer
(cd "$SHOP" && pat docker compose up -d --no-build > /tmp/up 2>&1) || { cat /tmp/up; stop "today's printshop doesn't start"; }
online 8098; runs python; HAD="$(settings_of)"; PRINTS="$(prints)"
say "somebody has a printshop with the Python server"

# ── what happens ──

case "$1" in
  one-only)
    ! trial start || stop "it switched, with a printer that only takes one connection"
    grep -q "wasn't switched" /tmp/said || stop "it stopped for another reason"
    grep -E "lost|didn't get" /tmp/said
    runs python; nothing_left; online 8098
    say "a printer that only takes one connection: nothing was switched" ;;
  doesnt-start)
    ! trial start || stop "it went on with a server that doesn't start"
    grep -q "Rust server doesn't start" /tmp/said || stop "it stopped for another reason"
    runs python; nothing_left; online 8098; [ "$(settings_of)" = "$HAD" ] || stop "something's different about it now"
    say "a Rust server that doesn't start: the Python one is back by itself" ;;
  undo)
    set_price 31; trial start || stop "it didn't start"
    set_price 42; [ "$(price)" = 42.0 ] || stop "the Rust server didn't save it: $(price)"
    trial undo || stop "undo failed"
    runs python; nothing_left; online 8098
    [ "$(price)" = 31.0 ] || [ "$(price)" = 31 ] || stop "it isn't as before: $(price)"
    grep -q 42 "$SHOP"/updates/during-trial-*/settings.json || stop "what changed is lost"
    say "undone: the data is as before the trial, and what changed during it is set aside" ;;
  whole-trial)
    trial start || stop "it didn't start"; BEGAN=$SECONDS
    runs printshop; [ "$(settings_of)" = "$HAD" ] || stop "more than the server was changed: $(settings_of) instead of $HAD"
    say "$(tail -1 /tmp/said)"
    [ "$(ls "$NEW/trial/data" | grep -cE 'auth|bambu|invite|secret')" = 0 ] || stop "the copy has what it shouldn't"
    [ "$(stat -c %a "$NEW/trial" "$SHOP/updates/before-trial" | xargs)" = "700 700" ] || stop "others can read a copy"
    [ -f "$SHOP/updates/before-trial/a-secret.json" ] || stop "the copy from before isn't whole"
    ! docker exec printshop-trial-python touch /prints/new 2> /dev/null || stop "the Python one can write to the projects"
    ! docker inspect printshop-trial-python printshop-trial-watcher --format '{{range .Mounts}}{{.Source}} {{end}}' | grep -q "$SHOP/data" || stop "it has the owner's data"
    reaches() { docker exec -i printshop-trial-python python -c 'import socket, sys; socket.create_connection((sys.argv[1], int(sys.argv[2])), 3)' "$@" 2> /dev/null; }
    reaches "$ADDRESS" 8883 || stop "it can't reach the printer"
    GATEWAY="$(docker network inspect printshop_default --format '{{(index .IPAM.Config 0).Gateway}}')"
    python3 -m http.server 8883 --bind "$GATEWAY" > /dev/null 2>&1 & sleep 1
    ! reaches "$GATEWAY" 8883 && ! reaches 1.1.1.1 443 && ! reaches github.com 443 || stop "it can reach more than the printer"
    say "the Python one can't change the projects, doesn't have the owner's data, and only reaches the printer"

    sleep $((95 > SECONDS - BEGAN ? 95 - SECONDS + BEGAN : 0))   # at least one whole print
    trial compare || stop "they aren't the same"
    grep -q "same prints, [1-9]" /tmp/said || stop "no whole print"
    sed 's/^/    /' /tmp/said; say "both are the same"

    # What's different is found: a print, and the printer lost by the Rust one alone
    docker stop -t 0 printshop > /dev/null
    python3 - "$SHOP/data/prints.json" <<'P'
import json, sys
with open(sys.argv[1]) as file: prints = json.load(file)
[p for p in prints if p["result"] == "finished"][-1]["result"] = "stopped"
with open(sys.argv[1], "w") as file: json.dump(prints, file)
P
    sleep 45; docker start printshop > /dev/null; online 8098; sleep 11; set_price 42
    ! trial compare || stop "it didn't see what's different"
    grep -q "result: 'finished' and 'stopped'" /tmp/said && grep -q "only Rust: " /tmp/said || stop "it missed something"
    say "a print that was recorded differently, and a gap that only the Rust one has, are found"

    trial stop || stop "stop failed"
    runs python; nothing_left; online 8098; [ "$(settings_of)" = "$HAD" ] || stop "something's different about it now"
    case "$(price)" in 42|42.0) ;; *) stop "what was changed during the trial is lost" ;; esac
    [ "$PRINTS" = "$(prints)" ] || stop "the projects changed"
    say "the owner's printshop has the Python server again, with what was changed during the trial" ;;
esac
