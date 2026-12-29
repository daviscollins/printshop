#!/bin/bash
# Makes a release from the dev branch, on this computer only: ./release.sh 1.6.0
# main gets one new commit holding everything on dev plus the finished page (app/dist), so whoever downloads it has
# nothing to build. dev itself never has the page in it. Needs Node. Nothing is pushed: it ends with how to do that.
set -euo pipefail
export PATH="/opt/homebrew/bin:/usr/local/bin:$PATH"
cd "$(dirname "$0")"
stop() { echo "$1"; exit 1; }

VERSION="${1:-}"; TAG="v$VERSION"
[[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || stop "Use: ./release.sh 1.6.0"
! git rev-parse -q --verify "refs/tags/$TAG" >/dev/null || stop "$TAG already exists."
DEV="$(git rev-parse --verify 'refs/heads/dev^{commit}')"; MAIN="$(git rev-parse --verify 'refs/heads/main^{commit}')"
! git worktree list --porcelain | grep -qx 'branch refs/heads/main' || stop "main is checked out. Switch that folder to dev first."
# Release commits are merges. Anything else that's only on main would be lost from the release.
[ -z "$(git rev-list --no-merges "$DEV..$MAIN")" ] || stop "main has commits that dev doesn't. Bring them to dev first."

TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
echo "Building the page from dev ($(git rev-parse --short "$DEV"))"
git archive "$DEV" | tar -x -C "$TMP"
(cd "$TMP/web" && npm ci --silent && PRINTSHOP_RELEASE="$VERSION" npm run build --silent -- --logLevel warn)
[ -s "$TMP/app/dist/index.html" ] || stop "The build didn't write app/dist/index.html."
grep -qF "\"version\":\"$VERSION\",\"release\":true" "$TMP/app/dist/version.json" || stop "The page doesn't say that it's $VERSION."

# Put together outside any working folder, so no branch is switched and nothing unfinished can get in
export GIT_INDEX_FILE="$TMP/index"
git read-tree "$DEV"
git --work-tree="$TMP" add -f app/dist
TREE="$(git write-tree)"
unset GIT_INDEX_FILE
COMMIT="$(git commit-tree "$TREE" -p "$MAIN" -p "$DEV" -m "printshop $VERSION" -m "Everything on dev, with the finished page in app/dist.")"
git tag -a "$TAG" "$COMMIT" -m "printshop $VERSION"
git update-ref -m "release $VERSION" refs/heads/main "$COMMIT" "$MAIN"

echo "$TAG is ready on main, with the page. Still to do:"
echo "  git push origin main $TAG"
echo "  gh release create $TAG --verify-tag --title \"printshop $VERSION\" --notes-file <file>"
