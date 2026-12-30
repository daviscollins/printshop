#!/bin/bash
# Says which commits on dev this branch doesn't have yet, and whether today's server changed after the recordings were made.
# Only warns: a fix is carried over in its own time. With "fetch" it asks GitHub first.
set -euo pipefail
cd "$(dirname "$0")/.."
[ "${1:-}" != fetch ] || git fetch -q origin dev
behind=0
# Whichever of the two is further. In a copy with only this branch, as on GitHub, there's nothing to compare
for dev in origin/dev dev; do
  git rev-parse -q --verify "$dev^{commit}" >/dev/null || continue
  missing="$(git log --oneline "HEAD..$dev")"
  if [ -n "$missing" ]; then behind=1; echo "$dev has what this branch doesn't:"; sed 's/^/  /' <<< "$missing"; fi
done
from="$(cat compare/recorded-from.txt)"
if git cat-file -e "$from^{commit}" 2>/dev/null && ! git diff --quiet "$from" HEAD -- app tests; then
  behind=1; echo "Today's server or its tests changed after $from, when they were recorded. Run compare/record.py"
fi
[ "$behind" = 1 ] || echo "Nothing to carry over."
