# Implementation Plan: Bambu Lab X2D Support

**Branch**: `004-x2d-support` (built on `next` in the dev worktree, lands on `dev`) | **Date**: 2026-12-27 | **Spec**: [spec.md](./spec.md)

## Summary

A fifth model, and the first with two nozzles. Three assumptions have to go first: that a
printer has one nozzle, that it holds one hotend, and that the report's top-level nozzle
readings describe it. An X2D is read from `device.extruder` and `device.nozzle`, where id 1 is
the main nozzle. See [research.md](./research.md).

## Technical Context

**Language/Version**: Python (the image's), TypeScript 7 and Svelte 5

**Primary Dependencies**: standard library, `cryptography`; no new ones

**Storage**: JSON files in `data/`

**Testing**: `unittest` in the `printshop:local` image; `vitest` and `svelte-check` in `web/`

**Target Platform**: OrbStack containers on macOS; current browsers

**Project Type**: web app with a small server

**Performance Goals**: none new

**Constraints**: read-only toward the printer and Bambu; no X2D to test on

**Scale/Scope**: one owner, one printer, five models

## Constitution Check

| Principle | How the design meets it | Result |
|---|---|---|
| I. Nothing lost | No migration; hotends set aside, never removed | Pass |
| II. Read-only | Unchanged | Pass |
| III. Closed by default | No new route or secret; new readings are ones guests may see | Pass |
| IV. Small | No dependency; model facts stay in the model files; any AMS mix on either nozzle | Pass |
| V. Checked | Server and page tests; untried on hardware is tagged and said | Pass |
| VI. Interface | Labels, readings and drawing are shown before and after, and approved | Pass |

Rechecked after design: no violations.

## Project Structure

### Documentation (this feature)

```text
specs/004-x2d-support/
├── spec.md, plan.md, research.md, data-model.md, quickstart.md, bambu-notes.md
├── contracts/printer-state.md
└── tasks.md    (made by /speckit-tasks)
```

### Source Code

```text
app/printshop/     models.py, printer.py, maintenance.py, accessories.py, order_parts.py
web/src/           lib/models.ts, types.ts, printer/ (Ams, PrinterPanel), equipment/
                   (PrinterArt, Equipment, care, parts, bambu), demo/, styles/
tests/             test_models, test_printer, test_library, test_orders, test_maintenance
PRINTSHOP.md, README.md
```

**Structure Decision**: the existing layout; no new module.

## Order of work

1. `nozzles` in the model descriptions, and `nozzle` becoming a list, with the four printers
   behaving as before.
2. Reading an X2D: model, nozzles, temperatures, what each AMS feeds (User Story 1).
3. Showing them: panel, AMS labels, Equipment line, drawing (User Story 2).
4. Two hotends, starter kit, accessories, order names and upkeep (User Story 3).
5. Demo, README and manual (User Story 4).

The model stays `offered: false` until step 4 is in.

## Risks

- Main and auxiliary rest on Studio's files. If an owner reports them swapped, it's one line.
- Reports of changes only, if the X2D sends them, are untested.

## Before release

The owner approves the visible changes on the dev demo. The release is 1.4.0, since it adds a
printer.

## Complexity Tracking

None.
