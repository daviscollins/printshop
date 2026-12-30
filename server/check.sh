#!/bin/bash
# Checks the server: formatting, common mistakes, tests, the rules in a browser's terms, and the packages.
# Needs only Docker. "check.sh format" fixes the formatting instead.
set -euo pipefail
cd "$(dirname "$0")"
IMAGE=printshop-checks:local
CACHE=printshop-rust-cargo # a Docker volume with downloads and builds. It's safe to delete
# Each copy of this folder builds in its own place: Cargo goes by dates, and would take one for the other
BUILDS="/cache/builds/$(cksum <<< "$PWD" | cut -d' ' -f1)"

RUST="$(awk '$1 == "FROM" && $2 ~ /^rust:/ {print $2; exit}' Dockerfile)"
docker build -q --build-arg "RUST=$RUST" -t "$IMAGE" - < checks.Dockerfile >/dev/null
# The list of what the server answers is beside this folder, and a test reads it from there
LISTS=specs/016-rust-server/contracts
inside() { docker run --rm --init -v "$PWD:/server:${MODE:-ro}" -v "${PWD%/*}/$LISTS:/$LISTS:ro" -v "$CACHE:/cache" -e CARGO_HOME=/cache/cargo -e CARGO_TERM_COLOR=never -w /server "$IMAGE" "$@"; }

case "${1:-}" in
  "") ;;
  format) MODE=rw inside cargo fmt --all; exit ;;
  *) echo "Usage: $0 [format]"; exit 1 ;;
esac

RESULTS="$(mktemp -d)"; trap 'rm -rf "$RESULTS"' EXIT
CHECKS=()
# Each has a folder of its own to build in, or they'd wait for each other
check() { # check <name> <command...>
  local name="$1"; shift; CHECKS+=("$name")
  { "$@" > "$RESULTS/$name.log" 2>&1 && touch "$RESULTS/$name.ok"; } &
}
mistakes() {
  inside cargo clippy --locked --offline --workspace --all-targets --target-dir "$BUILDS/mistakes" -- -D warnings || return 1
  # A forbidden name that doesn't exist is only a warning to it
  ! grep -q "does not refer to" "$RESULTS/mistakes.log"
}
listed() { diff <(sed -n '/^\[workspace.dependencies\]/,/^\[workspace.lints/s/^\([a-z0-9_-]*\) = .*/\1/p' Cargo.toml | grep -vx rules | sort) <(sed -n 's/^| `\([^`]*\)`.*/\1/p' PACKAGES.md | sort); }

inside cargo fetch -q --locked >/dev/null
check formatting inside cargo fmt --all --check
check mistakes mistakes
check tests inside cargo test --no-fail-fast --locked --offline --workspace --target-dir "$BUILDS/tests"
check browser inside cargo check --locked --offline -p rules --target wasm32-unknown-unknown --target-dir "$BUILDS/browser"
check problems inside cargo audit --deny warnings
check packages listed # PACKAGES.md and Cargo.toml have the same ones
check colors diff ../app/printshop/catalog.json rules/src/catalog.json # both servers know the same filaments
wait

failed=0
for name in "${CHECKS[@]}"; do
  if [ -e "$RESULTS/$name.ok" ]; then echo "✓ $name"; else failed=1; echo "✗ $name"; sed 's/^/    /' "$RESULTS/$name.log"; fi
done
../compare/behind.sh | sed "s/^/  /" # only a warning
[ "$failed" = 0 ] || exit 1
echo "all good"
