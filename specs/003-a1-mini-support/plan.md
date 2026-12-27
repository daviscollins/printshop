# Implementation Plan: Bambu Lab A1 mini Support

**Branch**: `003-a1-mini-support` (built on `next` in the dev worktree, lands on `dev`) | **Date**: 2026-12-26 | **Spec**: [spec.md](./spec.md)

## Summary

A fourth model description, a drawing and a job list. Three assumptions have to go first,
because the mini breaks them: that a model's id can be found inside a name, that every printer
has its own hotends, and that every plate is the same size. Two faults in the A1 support are
fixed on the way. See [research.md](./research.md).

## Technical Context

**Language/Version**: Python (the image's), TypeScript 7 and Svelte 5

**Primary Dependencies**: standard library, `cryptography`; no new ones

**Storage**: JSON files in `data/`

**Testing**: `unittest` in the `printshop:local` image; `vitest` and `svelte-check` in `web/`

**Target Platform**: OrbStack containers on macOS; current browsers

**Project Type**: web app with a small server

**Performance Goals**: none new

**Constraints**: read-only toward the printer and Bambu; no mini to test on

**Scale/Scope**: one owner, one printer, four models

## Constitution Check

| Principle | How the design meets it | Result |
|---|---|---|
| I. Nothing lost | No migration; old plates and hotends keep their meaning | Pass |
| II. Read-only | Unchanged | Pass |
| III. Closed by default | No new route or secret | Pass |
| IV. Small | No dependency; model facts stay in the two model files | Pass |
| V. Checked | Server and page tests; untried on hardware is tagged and said | Pass |
| VI. Interface | The drawing and setup are shown and approved before they land | Pass |

Rechecked after design: no violations.

## Project Structure

### Documentation (this feature)

```text
specs/003-a1-mini-support/
├── spec.md, plan.md, research.md, data-model.md, quickstart.md
├── contracts/printer-models.md
└── tasks.md    (made by /speckit-tasks)
```

### Source Code

```text
app/printshop/     models.py, accessories.py, order_import.py, order_parts.py
web/src/           lib/models.ts, types.ts, equipment/ (PrinterArt, Equipment, bambu, parts,
                   setup), demo/, styles/equipment.css
tests/             test_models, test_library, test_orders, test_maintenance, test_printer
PRINTSHOP.md, README.md
```

**Structure Decision**: the existing layout; no new module.

## Order of work

1. Name matching, hotend groups and plate sizes, with the three printers behaving as before.
2. The two A1 fixes.
3. The mini: description, jobs, setup, demo and drawing (User Story 1).
4. What fits it: accessories and order import (User Story 2).
5. Demo fresh start, README and manual (User Story 3).

## Before release

The owner checks the **Confirm** rows. The release is 1.3.0, since it adds a printer.

## Complexity Tracking

None.
