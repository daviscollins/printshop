# Implementation Plan: Bambu Lab A1 and AMS lite Support

**Branch**: `002-a1-support` (built on `next` in the dev worktree, lands on `dev`) | **Date**: 2026-12-26 | **Spec**: [spec.md](./spec.md)

## Summary

Describe the A1 as a third model, next to the P2S and P1S, and let each model say which AMS units
it takes and whether one sits on top of it. The AMS lite gets its own desk drawing and Equipment
drawing, its own upkeep job and spares. Accessories are offered by what fits. See
[research.md](./research.md).

## Technical Context

**Language/Version**: Python (the image's), TypeScript 7 and Svelte 5

**Primary Dependencies**: standard library, `cryptography`; no new ones

**Storage**: JSON files in `data/`

**Testing**: `unittest` in the `printshop:local` image; `vitest` and `svelte-check` in `web/`

**Target Platform**: OrbStack containers on macOS; current browsers

**Project Type**: web app with a small server

**Performance Goals**: the lite drawing is static SVG that redraws only when a slot changes

**Constraints**: read-only toward the printer and Bambu; firewall unchanged; no A1 to test on

**Scale/Scope**: one owner, one printer, three models

## Constitution Check

| Principle | How the design meets it | Result |
|---|---|---|
| I. Nothing lost | No migration; units, parts and upkeep are shelved, not deleted | Pass |
| II. Read-only | Same status request, at most once in 5 minutes for a full one | Pass |
| III. Closed by default | No new route or secret; owner-only rules unchanged | Pass |
| IV. Small | No new dependency; model facts stay in the two model files | Pass |
| V. Checked | Made-up A1 and lite reports; untried on hardware is said in the docs | Pass |
| VI. Interface | Drawings shown before and after and approved; aligned by measuring | Pass |

Rechecked after design: no violations.

## Project Structure

### Documentation (this feature)

```text
specs/002-a1-support/
├── spec.md, plan.md, research.md, data-model.md, quickstart.md, mockup-c.html
├── contracts/  (desk.md, http-api.md, printer-models.md)
└── tasks.md    (made by /speckit-tasks)
```

### Source Code

```text
app/printshop/
├── models.py          A1, its jobs, `ams` per model
├── printer.py         a lite without `info`; no lite readings
├── setup_wizard.py    AMS per model; supported-models wording
├── accessories.py     lite or boxed; AMS on model change; `fits` on spares; "A1 mini"
├── maintenance.py     jobs for the AMS in use
└── order_parts.py, order_import.py   A1 apart from A1 mini
web/src/
├── lib/models.ts, types.ts
├── printer/           AmsLite.svelte (new), slot labels shared with Ams.svelte, PrinterPanel
├── equipment/         A1 and lite drawings, scene layout, bambu.ts by fit
├── setup/Wizard.svelte
└── demo/              A1, lite, its jobs and history
tests/                 test_models, test_printer, test_library, test_setup, test_maintenance, test_orders
PRINTSHOP.md, README.md
```

**Structure Decision**: the existing layout, with one new component.

## Order of work

1. `ams` per model, with the P2S and P1S behaving as before. A1 described, not yet offered.
   Steps 2 and 3 land on `dev` together, so the A1 is never offered there without its upkeep.
2. A1 and lite reports, wizard, demo (User Story 1), with the desk, A1 and lite drawings shown early.
3. Upkeep (User Story 2).
4. "Add accessory" and order import (User Story 3).
5. Other AMS units on an A1 and model changes (User Story 4).
6. Demo fresh start for the A1 (User Story 5).

The manual and README change with each step.

## Before release

The owner checks the **Confirm** rows in [research.md](./research.md), above all the upkeep
(SC-004).

## Complexity Tracking

None.
