# Checking Filament Looks

## Tests

In the `next` worktree, the server tests in the `printshop:local` image as `PRINTSHOP.md` shows, and in `web/`:

```bash
npm run check && npm test
```

## On the demo

Start the dev demo (`printshop-dev.local`) and check:

| Do | Expect |
|---|---|
| Open a Dawn Radiance spool | Four colors, matching the drawing; no add or remove |
| Change its second color and save | Only that one changes, on every Dawn Radiance spool |
| Reset | Bambu's four colors again |
| Look at Blue Hawaii | Split half and half |
| Look at a Galaxy, a Marble and a Metal spool | Colored glitter, dull specks, fine shimmer, each easy to tell apart |
| Remove all glitter from the Galaxy one | White glitter |
| Add a Polymaker spool with three colors, side by side, and glitter | Drawn that way on the shelf, the card and swatches |
| Add a second spool of it | Prefilled with the same look |
| Choose brand Other, and Bambu material and color Not listed | A name field appears; saved and shown |
| View as a guest | Looks shown, nothing editable |

## Before it lands

Before and after pictures of the shelf, the card and the add step, approved by the owner. The owner compares the shipped
glitter and speck colors with their rolls.
