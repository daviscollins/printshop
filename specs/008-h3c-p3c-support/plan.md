# Implementation Plan: Bambu Lab H3C and P3C Support

**Branch**: `008-h3c-p3c-support` (built on `next` in the dev worktree, lands on `dev`) | **Date**: 2026-12-27 | **Spec**: [spec.md](./spec.md)

## Summary

Two models, and the first with a rack of tools and an AMS of their own. Four assumptions have to go
first: that an AMS has at most four slots and is an accessory, that a printer has one or two nozzles,
that fitted hotends are alike and can be counted, and that upkeep comes due by date or prints. A tool
is followed by its position in the report, and a slot is marked as printing only when the printer's
two ways of saying so agree. See [research.md](./research.md).

## Technical Context

**Language/Version**: Python (the image's), TypeScript 7 and Svelte 5

**Primary Dependencies**: standard library, `cryptography`; no new ones

**Storage**: JSON files in `data/`

**Testing**: `unittest` in the `printshop:local` image; `vitest` and `svelte-check` in `web/`

**Target Platform**: OrbStack containers on macOS; current browsers

**Project Type**: web app with a small server

**Performance Goals**: none new

**Constraints**: read-only toward the printer and Bambu; no H3C or P3C to test on, and no full P3C
report to go by

**Scale/Scope**: one owner, one printer, seven models; up to 9 tools, and 25 slots with four
four-slot AMS units

## Constitution Check

| Principle | How the design meets it | Result |
|---|---|---|
| I. Nothing lost | No migration. Tools are set aside, never removed. Correcting a wrong model keeps connection, spools and history | Pass |
| II. Read-only | Unchanged: only the status request | Pass |
| III. Closed by default | No new route. Tool serial numbers never leave the server, and the wrong-model note is the owner's only. Both tested | Pass |
| IV. Small | No dependency or module. Rack size and own AMS are model facts, so no code asks for "H3C". One printer at a time | Pass |
| V. Checked | Server and page tests, a tool change tested frame by frame. Untried on hardware is tagged and said | Pass |
| VI. Interface | Panel, drawing and cards are shown before and after, and approved. Slots and tools share one grid | Pass |

Rechecked after design: no violations.

## Project Structure

### Documentation (this feature)

```text
specs/008-h3c-p3c-support/
├── spec.md, plan.md, research.md, data-model.md, quickstart.md, printer-notes.md
├── contracts/printer-state.md, contracts/desk.md
├── checklists/requirements.md
└── tasks.md    (made by /speckit-tasks)
```

### Source Code

```text
app/printshop/     models.py, printer.py, accessories.py, maintenance.py, setup_wizard.py,
                   state.py, print_log.py, order_parts.py, order_import.py
web/src/           lib/models.ts, types.ts, printer/ (Ams, PrinterPanel, SlotLabel, Tube),
                   equipment/ (PrinterArt, AmsArt, Setup, Equipment, PartArt, PartEditor,
                   AddPart, care, parts, bambu, setup), setup/, demo/, styles/
tests/             test_models, test_printer, test_library, test_orders, test_maintenance
PRINTSHOP.md, README.md
```

**Structure Decision**: the existing layout; no new module. If reading the tools makes `printer.py`
hard to follow, it may move to its own file.

## Order of work

1. **Make room**: `tools` and `own_ams` on every model, jobs with `hours`, `codes` and `needs`, and all
   warnings passed to upkeep. The five printers behave as before.
2. **Connect and track** (User Story 1): serials, 9 and 7 slots, occupied slots, the printing slot,
   zones, setup without an AMS, and the wrong-model note.
3. **The tools** (User Story 2): reading them, the panel's row, the label, outside filament.
4. **External AMS units** (User Story 3): "Tool 1", and telling them from the built-in one.
5. **Equipment and upkeep** (User Story 4): the `tool` kind and its matching, starter kits, orders,
   jobs, the tower drawing.
6. **Demo, README and manual** (User Story 5).
7. **The minimal desk** (User Story 6), before step 4, so that steps 4 to 6 are built for both desks. It's
   a component beside `Desk.svelte`, using the same labels, live print and header. Whether to use it is kept
   in the browser with the other looks (`prefs.svelte.ts`), and the default comes from `tools` in the model,
   not from a printer's name.

Both stay `offered: false` until step 5 is in. The look of steps 3 and 5 is shown on the dev demo
first, since the panel has never held nine of anything.

## Risks

- **The P3C rests on the H3C.** No full P3C report was found, only parts. If its reports differ, slots or tools
  could be missing. They would be left out, not wrong, and the "Beta" tag stays.
- **A tool change is the hardest moment to read.** The rule prefers marking nothing to marking the wrong
  slot, so a short print between changes could miss a spool in the print's record. A tagged spool's
  weight comes from the printer either way.
- **Correcting a wrong model touches history.** The print log is relabeled only when the serial number
  proves the model, and not when a real printer of the old model shows in the account's history.
- **Whether a serial number is the tool's or its hotend's** isn't known. A wrong guess leaves a note at
  a position instead of with a tool.

One report from each printer, private details removed, during a print that changes tools, would settle
most of this. It isn't needed to start.

## Before release

The owner approves the visible changes on the dev demo. It is a MINOR release, since it adds printers.
Its notes say that both are untried on hardware, and ask H3C and P3C owners what they see.

## Complexity Tracking

None.
