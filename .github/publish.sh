#!/bin/bash
# What images.yml does, so that it can be tried without GitHub.
#   publish.sh build REGISTRY TAG KIND    builds both containers for this machine's kind of processor, and publishes them
#   publish.sh join REGISTRY TAG [KIND…]  makes one of what every kind has published
set -euo pipefail
cd "$(dirname "$0")/.."
WHAT="$1" REGISTRY="$2" TAG="$3"; shift 3
for FOLDER in server net; do
  case "$FOLDER" in server) IMAGE="$REGISTRY/printshop" ;; net) IMAGE="$REGISTRY/printshop-net" ;; esac
  if [ "$WHAT" = build ]; then
    # The cache is what lets a build elsewhere take the layers instead of making them
    docker buildx build --push --provenance=false --cache-to type=inline --tag "$IMAGE:$TAG-$1" "$FOLDER"
  else
    NAMES=(--tag "$IMAGE:$TAG"); PARTS=()
    # Everyone's computer looks at latest, so a test release may not move it
    if [[ "$TAG" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then NAMES+=(--tag "$IMAGE:latest"); fi
    if [ $# -gt 0 ]; then KINDS=("$@"); else KINDS=(amd64 arm64); fi
    for KIND in "${KINDS[@]}"; do PARTS+=("$IMAGE:$TAG-$KIND"); done
    docker buildx imagetools create "${NAMES[@]}" "${PARTS[@]}"
  fi
done
