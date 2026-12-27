#!/bin/sh
# Puts the mockups beside the built demo. Run from the repository's folder, after `npm run build:demo`.
for name in finishing; do
  { sed 's#</body>##; s#</html>##' web/dist-demo/index.html; echo "<script>"; cat "specs/006-filament-usage/mockups/$name.js"; echo "</script></body></html>"; } >"web/dist-demo/mock-$name.html"
done
