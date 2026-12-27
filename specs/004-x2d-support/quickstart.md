# Quickstart: checking the X2D

Nothing here touches the real printer or data.

## Checks

```sh
cd web && npm run check && npm test
docker run --rm -v "$PWD:/src:ro" -w /src printshop:local python -B -m unittest discover tests
```

## On the dev demo (`./dev-site.sh`, from the `next` worktree)

1. Fresh start, pick X2D: tagged Beta, boxed AMS units only.
2. The panel reads main and auxiliary temperatures; each AMS says which nozzle it feeds.
3. Equipment: the X2D drawing, "On the printer now" with both nozzles, two hotends on.
4. Put a third hotend on: the oldest comes off.
5. Upkeep has both extruders, the camera and the filter.
6. Switch to P2S and back: one hotend stays on, then both return.
7. Check 1 to 5 on a phone width too.

## Tests must cover

- `20P` is an X2D.
- Id 1 is main and 0 auxiliary, for size, material, temperature and AMS units.
- `0xE` with and without the switch bit; a unit with no `info`.
- A `device` report holding only extruders keeps the nozzles.
- Two hotends, a third, one entry of several, and P2S to X2D and back.
- The starter kit, with two cutters and three hotends, adds nothing twice.
- Orders: "H2/P2S/X2D" fits an X2D; "Purge Wiper - X2D" is flagged on a P2S.
- P2S, P1S, A1 and A1 mini unchanged.
