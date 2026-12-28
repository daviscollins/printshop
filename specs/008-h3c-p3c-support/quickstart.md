# Quickstart: checking the H3C and P3C

Nothing here touches a real printer or real data. Shapes are in [contracts/](./contracts/), jobs and
rules in [data-model.md](./data-model.md).

## Checks

```sh
cd web && npm run check && npm test
docker run --rm -v "$PWD:/src:ro" -w /src printshop:local python -B -m unittest discover tests
```

The second runs from the repository's root.

## On the dev demo (`./dev-site.sh`, from the `next` worktree)

For the H3C, then the P3C:

1. Fresh start, pick it: tagged Beta, and no question about an AMS.
2. The panel has 9 (or 7) numbered slots, each with its tool under it. Measure that they line up.
3. The printing tool and its temperature are on the print's label. Only one slot is marked.
4. Equipment: the tower drawing, a card for each tool. The P3C has positions 6 and 7 empty.
5. P3C: add a sixth tool and put it on. Nothing else comes off.
6. Add an AMS 2 Pro: it says "Tool 1", and the built-in AMS doesn't change.
7. Upkeep: axes and belts have no date, the filter counts in hours.
8. Switch to a P2S and back: tools return to their positions, spools keep their weights.
9. Repeat 2 to 4 at phone width, and in both folded layouts: no sideways scrolling.
10. Leave the fresh start: the filled demo is as it was.

## Tests must cover

**Reading reports**

- `32X` is an H3C and `331` a P3C.
- All 9 and 7 slots, by unit 32 and 33 and by another unit number with the right type.
- Occupied slots from bits 28 and 37.
- Printing: each built-in slot, an external AMS, an AMS HT, and outside filament on tools 1 and 8.
- A tool change frame by frame: `snow` ahead of `tray_now`, `tray_now` 255, `src_id` unlike `tar_id`.
  No spool is credited early, and a print of 20 changes never gives a parked tool's temperature.
- One tool reported alone, a tool returned, one taken out, none on the head.
- A cutter, an unknown type letter, and a tool with no size.
- `dry_time` with nothing drying shows nothing. Two zones, one zone, none.
- A P3C's removed spool that still reads as loaded can be corrected by hand.

**Equipment and upkeep**

- Tools match by `sn`, position, spare, then new. No `sn`. Two swapped positions. A changed `sn`.
- The starter kit and the first report together give nine tools, not eighteen.
- `sn` is in no state the page is sent, owner or guest.
- Each warning code makes its job due, also as the seventh warning. "I did this" clears it.
- The filter at 1439 and 1440 hours.
- Dryer jobs on a P3C with and without one, and with the printer off.
- "Lubricant grease" doesn't answer for "Grease for Toolhead", or the reverse.
- Orders: an "H3C/P3C" hotend, a P3C PrintTool on an H3C, a 256 mm plate on an H3C.

**Everyone else**

- An installation saved as a P2S with a `32X` serial is told, switches, keeps its connection, and
  keeps its hours. One with history from a real P2S keeps that apart.
- P2S, P1S, A1, A1 mini and X2D states are the same before and after, apart from the new fields.

## What can't be checked here

A real printer. Before "Beta" goes, an owner confirms slots, the printing tool and filament used on
each. Until then the release notes say it is untried on hardware.
