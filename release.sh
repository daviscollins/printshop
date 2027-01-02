#!/bin/bash
# Makes a release from the dev branch, on this computer only: ./release.sh 1.6.0
# ./release.sh --test 1.8.0-test.1 makes one for those who want to try it. main stays as it is, and nobody is offered it.
# main gets one new commit holding everything on dev plus the finished page (app/dist), so whoever downloads it has
# nothing to build. dev itself never has the page in it. Needs Node. Nothing is pushed: it ends with how to do that.
set -euo pipefail
export PATH="/opt/homebrew/bin:/usr/local/bin:$PATH"
cd "$(dirname "$0")"
stop() { echo "$1"; exit 1; }

NUMBER='[0-9]+\.[0-9]+\.[0-9]+'; TEST=""
if [ "${1:-}" = --test ]; then TEST=1; NUMBER="$NUMBER-test\.[0-9]+"; shift; fi
VERSION="${1:-}"; TAG="v$VERSION"
[[ "$VERSION" =~ ^$NUMBER$ ]] || stop "Use: ./release.sh 1.6.0 or ./release.sh --test 1.8.0-test.1"
! git rev-parse -q --verify "refs/tags/$TAG" >/dev/null || stop "$TAG already exists."
DEV="$(git rev-parse --verify 'refs/heads/dev^{commit}')"; MAIN="$(git rev-parse --verify 'refs/heads/main^{commit}')"
[ -n "$TEST" ] || ! git worktree list --porcelain | grep -qx 'branch refs/heads/main' || stop "main is checked out. Switch that folder to dev first."
# Release commits are merges. Anything else that's only on main would be lost from the release.
[ -n "$TEST" ] || [ -z "$(git rev-list --no-merges "$DEV..$MAIN")" ] || stop "main has commits that dev doesn't. Bring them to dev first."

TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
echo "Building the page from dev ($(git rev-parse --short "$DEV"))"
git archive "$DEV" | tar -x -C "$TMP"
# The page of a test release doesn't know which it is, so it never offers to install anything
if [ -n "$TEST" ]; then KNOWN=""; SAYS='{"version":"","release":false}'
else KNOWN="$VERSION"; SAYS="{\"version\":\"$VERSION\",\"release\":true}"; fi
(cd "$TMP/web" && npm ci --silent && PRINTSHOP_RELEASE="$KNOWN" npm run build --silent -- --logLevel warn)
[ -s "$TMP/app/dist/index.html" ] || stop "The build didn't write app/dist/index.html."
[ "$(cat "$TMP/app/dist/version.json")" = "$SAYS" ] || stop "The page doesn't say that it's $VERSION."
# Its own ready-made containers, since the ones called latest are for everyone
[ -z "$TEST" ] || sed -i.bak -E "s/^( *cache_from: .*):latest\"/\1:$TAG\"/" "$TMP/compose.yaml"
[ -z "$TEST" ] || [ "$(grep -c "cache_from: .*:$TAG\"" "$TMP/compose.yaml")" = 2 ] || stop "compose.yaml doesn't take $TAG's containers."

# Put together outside any working folder, so no branch is switched and nothing unfinished can get in
export GIT_INDEX_FILE="$TMP/index"
git read-tree "$DEV"
git --work-tree="$TMP" add -f app/dist compose.yaml
TREE="$(git write-tree)"
unset GIT_INDEX_FILE
if [ -n "$TEST" ]; then
  COMMIT="$(git commit-tree "$TREE" -p "$DEV" -m "printshop $VERSION" -m "Everything on dev, with the finished page in app/dist. For trying it out.")"
  git tag -a "$TAG" "$COMMIT" -m "printshop $VERSION"
  echo "$TAG is ready, with the page. main is as it was. Still to do:"
  echo "  git push origin $TAG"
  echo "  once the mac workflow is done, which drafts the release with the Mac app in it:"
  echo "  gh release edit $TAG --draft=false --prerelease --notes-file <file>"
  exit
fi
COMMIT="$(git commit-tree "$TREE" -p "$MAIN" -p "$DEV" -m "printshop $VERSION" -m "Everything on dev, with the finished page in app/dist.")"
git tag -a "$TAG" "$COMMIT" -m "printshop $VERSION"
git update-ref -m "release $VERSION" refs/heads/main "$COMMIT" "$MAIN"

echo "$TAG is ready on main, with the page. Still to do:"
echo "  git push origin $TAG"
echo "  once the images and mac workflows are done (the second drafts the release, with the Mac app in it):"
echo "  git push origin main"
echo "  gh release edit $TAG --draft=false --latest --notes-file <file>"
