#!/bin/sh
# Puts the mockup beside the built demo. Run from the repository's folder, after `npm run build:demo`.
{ sed 's#</body>##; s#</html>##' web/dist-demo/index.html; echo "<script>"; cat specs/009-multiple-printers/mockups/desks.js; echo "</script></body></html>"; } >web/dist-demo/mock-desks.html
