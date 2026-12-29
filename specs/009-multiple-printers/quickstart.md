# Quickstart: checking several printers

Nothing here touches a real printer or real data. Shapes are in [contracts/](./contracts/) and
[data-model.md](./data-model.md).

## Checks

```sh
cd web && npm run check && npm test
docker run --rm -v "$PWD:/src:ro" -w /src printshop:local python -B -m unittest discover tests
```

The second runs from the repository's root.

## On the dev demo (`./dev-site.sh`, from the `next` worktree)

1. The filled demo has one printer: no tray, and it looks as before.
2. Add an A1 mini. Its desk comes in front, the tray appears, and the P2S is as it was.
3. Open Equipment and switch. The top desk, the lower desk, hours, maintenance and board change together.
4. Open Filament and Projects and switch: tab, search and scroll position stay.
5. Read the other printer's progress in the tray. Let it finish: it says so without switching.
6. The boards: glue sticks on both, an A1 hotend on one, a 256 mm plate not on the mini's.
7. Use one glue stick at one desk: the count is lower at the other.
8. Put the only plate that fits both on the other printer: it comes off the first.
9. Mark a job done at one desk. It's still due at the other.
10. Add a second P2S: "P2S 2". Rename it, then remove it, then add it again: its upkeep is back.
11. Add an H3C: its desk is minimal, the tray is in the same place, and switching works both ways.
12. Reload: the same desk is in front. On another device, its own.
13. Four printers at 375 px wide and in both folded layouts: all in reach, nothing scrolls sideways but the tray.
14. "Reduce motion": no slide. Keyboard: arrows move along the tray.
15. Measure the tray's left edge against the wordmark and the AMS.

## Tests must cover

**Existing data**
- Each file from before, read and written back: the same for one printer, with nothing lost.
- The files with several printers, read by the rules of the last release: the first printer is intact.

**Two printers reporting in turn**
- Two prints at once: neither closes the other, and each spool loses its own print's use.
- Slot `0-1` picked by hand on one doesn't touch the other's.
- A finished spool in one isn't marked gone, or reopened, by the other's reports.
- A spool moved while the first printer is off, then the first comes back on.
- One is refused or unreachable, one is saved again: the other's connection stays open.
- The same model twice: tools, AMS units, upkeep and hours stay apart.
- Two prints of one name started a minute apart join with the right entries of the history.

**Accessories**
- For every pair of models, each of Bambu's products is on exactly the boards that it's sold for (SC-005).
- Totals in use never pass the count, through edits, use, deletion, removal and an AMS being plugged in.

**Closed by default**
- A guest's state, searched as text, has no serial, address, code, secret print name or cost, for any printer.
- A guest can't add, rename or remove a printer.
- A request without `printer` is refused when there are several.

## Speed (SC-008)

With four made-up printers, time the page's first drawing and a switch on a phone, against one printer. A person
shouldn't be able to tell.
