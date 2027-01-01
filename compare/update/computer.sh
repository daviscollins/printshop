#!/bin/bash
# Runs in a container of computer.Dockerfile, started by compare/update.sh: computer.sh <what somebody does>
# /releases has the project with every release in it, and /made-up the data of a few of them.
set -euo pipefail
SHOP=/home/pat/printshop; NEW="$NEW_RELEASE"; LAST="$LAST_RELEASE"
say() { echo "[$((SECONDS / 60))m$(printf %02d $((SECONDS % 60)))] $*"; }
stop() { say "✗ $*"; exit 1; }

# ── the computer ──

turn_on() {
  # Docker inside a container has to get out of the container's own group of processes first
  mkdir -p /sys/fs/cgroup/init; xargs -rn1 < /sys/fs/cgroup/cgroup.procs > /sys/fs/cgroup/init/cgroup.procs 2>/dev/null || true
  sed 's/ / +/g; s/^/+/' < /sys/fs/cgroup/cgroup.controllers > /sys/fs/cgroup/cgroup.subtree_control 2>/dev/null || true
  dockerd > /var/log/docker 2>&1 &
  for _ in $(seq 60); do docker info > /dev/null 2>&1 && break; sleep 0.5; done
  docker info > /dev/null 2>&1 || { tail -5 /var/log/docker; stop "Docker doesn't start"; }
  # printshop's containers get no further than this computer. Building still can, on a network of its own.
  iptables -I DOCKER-USER -i br-+ ! -o br-+ -j DROP
  # The registry with ready-made containers, under a name that Docker takes without https
  python3 - <<'P' &
import socket, threading
def pass_on(a, b):
    try:
        while part := a.recv(65536): b.sendall(part)
    except OSError: pass
    finally:
        for s in (a, b):
            try: s.shutdown(socket.SHUT_RDWR)
            except OSError: pass
with socket.create_server(("127.0.0.1", 5000), backlog=50) as here:
    while True:
        one = here.accept()[0]
        two = socket.create_connection(("printshop-update-registry", 5000))
        for pair in ((one, two), (two, one)): threading.Thread(target=pass_on, args=pair, daemon=True).start()
P
  # What starts update.sh, and GitHub saying which release is the newest
  printf '#!/bin/bash\n' | tee /usr/local/bin/systemctl > /usr/local/bin/loginctl
  cat > /usr/local/bin/curl <<'S'
#!/bin/bash
for url; do :; done
case "$url" in https://github.com/*/latest) echo "${url%/latest}/tag/v$(cat /newest)" ;; *) exec /usr/bin/curl "$@" ;; esac
S
  chmod +x /usr/local/bin/*
  while sleep 0.3; do
    [ ! -e "$SHOP/updates/ask/request" ] || (cd / && sudo -u pat UPDATE_SOURCE=/releases bash "$SHOP/update.sh") || true
  done > /dev/null 2>&1 &
}

# ── what somebody does ──

pat() { (cd "$SHOP" && sudo -u pat "$@"); }
household() { pat python3 /household.py "$@"; }
setup() { pat env "$@" ./setup.sh > /tmp/setup 2>&1 < /dev/null || { tail -30 /tmp/setup; stop "setup.sh failed"; }; }
runs() {   # whether it's the program of the version that should be running, with every restriction
  local command; command="$(docker inspect printshop --format '{{index .Config.Cmd 0}}')"
  [ "$command" = "$1" ] || stop "$command is running, not $1"
  [ "$(docker inspect printshop --format '{{.HostConfig.ReadonlyRootfs}} {{.HostConfig.CapDrop}} {{.HostConfig.SecurityOpt}} {{.HostConfig.NetworkMode}}' | sed 's/container:.*/container/')" \
    = "true [ALL] [no-new-privileges:true] container" ] || stop "a restriction is missing"
}
is_healthy() {   # Docker looks once a minute
  for _ in $(seq 75); do [ "$(health)" = starting ] || break; sleep 1; done
  [ "$(health)" = healthy ] || stop "Docker says it's $(health)"
}
health() { docker inspect printshop --format '{{.State.Health.Status}}'; }
install() {   # install RELEASE [MADE-UP DATA]
  sudo -u pat git clone -q /releases "$SHOP"; pat git reset -q --hard "v$1"
  if [ -n "${2:-}" ]; then
    sudo -u pat mkdir -m 700 "$SHOP/data"
    cp -R "/made-up/$2/data/." "$SHOP/data/"; cp -R "/made-up/$2/prints" /home/pat/prints; chown -R pat:pat "$SHOP/data" /home/pat/prints
  fi
  if [ ! -s "$SHOP/app/dist/index.html" ]; then   # the first releases had to be built by whoever installed them
    pat mkdir -p app/dist/assets; echo '<script src="/assets/page.js"></script>' | pat tee app/dist/index.html > /dev/null; pat touch app/dist/assets/page.js
  fi
  setup PRINTS=/home/pat/prints PUBLIC_HOST=shop.example.test UPDATES=1
  say "$1 is installed"
}
# Asks for it as the page does. The list of releases that the server has is written for it, since it can't ask GitHub.
update_to() {   # update_to RELEASE HOW-IT-SHOULD-END
  local begun ended
  echo "$1" > /newest
  pat docker compose stop -t 1 printshop 2> /dev/null
  pat python3 - "$1" <<'P'
import json, sys, time
with open("data/updates.json", "w") as file:
    json.dump({"tried": time.time(), "worked": time.time(), "failures": 0, "etag": "", "seen": "", "releases": [{"version": sys.argv[1], "date": "2026-12-30", "notes": "", "url": ""}]}, file)
P
  pat docker compose start printshop 2> /dev/null
  for _ in $(seq 50); do curl -sf -o /dev/null http://127.0.0.1:8098/api/ping && break; sleep 0.2; done
  rm -f "$SHOP/updates/status/update.json"; begun=$SECONDS; household install "$1"
  while :; do
    ended="$(sed -nE 's/.*"step": "(installed|refused|failed|put-back|stuck)", "reason": "([^"]*)".*/\1 \2/p' "$SHOP/updates/status/update.json" 2> /dev/null || true)"
    [ -z "$ended" ] || break
    [ $((SECONDS - begun)) -lt 900 ] || ended="nothing after 15 minutes"
    sleep 0.5
  done
  [ "$ended" = "$2" ] || { tail -40 "$SHOP/updates/update.log"; stop "the update to $1 ended with: $ended"; }
  say "the update to $1 ended as it should, with \"$ended\", after $((SECONDS - begun)) s"
}
still_there() { household look "/tmp/$2"; say "$3: $(household same "/tmp/$1" "/tmp/$2")" || stop "$3: something is lost: $(household same "/tmp/$1" "/tmp/$2" 2>&1)"; }
compiled() { [ "$(docker buildx du --verbose 2> /dev/null | grep -c "cargo build")" != 0 ]; }
go_back() {
  household add after; household look /tmp/after
  pat git checkout -q "v$LAST"; setup A=b; runs python
  still_there after back "back on $LAST"
}

what_somebody_does() {
  case "$1" in
    # Nothing's ready-made yet. Then it publishes, as GitHub does for a release
    publish)
      local begun=$SECONDS; mkdir /home/pat/prints; chown pat /home/pat/prints
      install "$NEW"; say "from nothing, with compiling, it took $((SECONDS - begun)) s"
      runs printshop; household add new
      cd "$SHOP"; local kind tag; kind="$(dpkg --print-architecture)"
      for tag in "v$NEW-test.1" "v$NEW"; do
        .github/publish.sh build localhost:5000 "$tag" "$kind" > /tmp/publish 2>&1 || { tail -20 /tmp/publish; stop "publishing failed"; }
        .github/publish.sh join localhost:5000 "$tag" "$kind" >> /tmp/publish 2>&1 || { tail -20 /tmp/publish; stop "joining failed"; }
        [ "$tag" = "v$NEW" ] || ! curl -sf -o /dev/null http://localhost:5000/v2/printshop/manifests/latest || stop "a test release became the latest"
      done
      say "published"
      is_healthy ;;
    ready-made)
      local begun=$SECONDS; mkdir /home/pat/prints; chown pat /home/pat/prints
      install "$NEW"; say "from nothing, with the ready-made containers, it took $((SECONDS - begun)) s"
      runs printshop ;;
    by-hand)
      install "$2" "$2"; runs python; household add before; household look /tmp/before
      pat git pull -q; setup A=b; runs printshop
      [ -z "$(pat git status --porcelain)" ] || stop "files differ from the release"
      still_there before new "updated from $2 to $NEW"; go_back ;;
    from-the-page)
      install 1.6.1 1.6.1; household add before; household look /tmp/before
      update_to "$LAST" "installed "; runs python
      update_to "$NEW" "installed "; runs printshop
      still_there before new "updated from $LAST to $NEW"; go_back ;;
    # One whose server doesn't start
    broken)
      install "$LAST" 1.6.1; household add before; household look /tmp/before
      update_to "$BROKEN_RELEASE" "put-back no-start"; runs python
      [ "$(pat git describe --tags)" = "v$LAST" ] || stop "not back on $LAST"
      still_there before back "put back by itself" ;;
    test-release)
      install "$LAST" 1.6.1; household add before; household look /tmp/before
      pat git fetch -q origin tag "v$NEW-test.1"; pat git checkout -q "v$NEW-test.1"; setup A=b; runs printshop
      still_there before test "the test release"
      household add tested; household look /tmp/tested
      pat git checkout -q main; setup A=b; runs python
      still_there tested back "back on $LAST"
      pat git checkout -q "v$NEW-test.1"; setup A=b
      pat git checkout -q main; pat git pull -q; setup A=b; runs printshop
      still_there tested new "on to $NEW" ;;
  esac
  if [ "$1" = publish ]; then compiled || stop "it says that nothing was compiled, so this can't tell"
  elif compiled; then grep -E "^#[0-9]+ (\[|CACHED|DONE|importing|ERROR|inferred)|cache" "$SHOP/updates/update.log" | tail -60; stop "it compiled, with everything ready-made"; fi
}
turn_on
what_somebody_does "$@"
say "✓"
