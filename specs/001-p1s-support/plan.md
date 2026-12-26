# Implementation Plan: Bambu Lab P1S Support

**Branch**: `001-p1s-support` (built on `next` in the dev worktree, lands on `dev`) | **Date**: 2026-12-26 | **Spec**: [spec.md](./spec.md)

## Summary

Make the printer model something the installation knows. A wizard in the app picks it and
collects the connection and the optional Bambu sign-in, replacing `connect.sh`. Everything that
differs between the P2S and P1S is described per model. Existing installations become P2S without
being asked. See [research.md](./research.md).

## Technical Context

**Language/Version**: Python (the image's), TypeScript 7 and Svelte 5

**Primary Dependencies**: standard library, `cryptography`; no new ones

**Storage**: JSON files in `data/`

**Testing**: `unittest` in the `printshop:local` image; `vitest` and `svelte-check` in `web/`

**Target Platform**: OrbStack containers on macOS; current browsers

**Project Type**: web app with a small server

**Performance Goals**: the wizard answers a connection attempt within 20 seconds

**Constraints**: read-only toward the printer and Bambu; firewall unchanged; no P1S to test on

**Scale/Scope**: one owner, one printer, two models

## Constitution Check

| Principle | How the design meets it | Result |
|---|---|---|
| I. Nothing lost | Migration only adds fields; upkeep and parts are shelved, not deleted | Pass |
| II. Read-only | Only the status request; model from the serial; Bambu calls are sign-in and reads | Pass |
| III. Closed by default | New routes owner-only; secrets never returned or logged; private addresses only | Pass |
| IV. Small | No new dependency; one module of model data on each side | Pass |
| V. Checked | Tests with made-up P1S reports; untried on hardware is said in the docs | Pass |
| VI. Interface | Wizard and P1S drawing are shown to the owner and approved before commit | Pass |

Rechecked after design: no violations.

## Project Structure

### Documentation (this feature)

```text
specs/001-p1s-support/
├── spec.md, plan.md, research.md, data-model.md, quickstart.md
├── contracts/  (http-api.md, printer-models.md)
└── tasks.md    (made by /speckit-tasks)
```

### Source Code

```text
app/printshop/
├── models.py          new: per-model data
├── setup_wizard.py    new: replaces connect.py (removed)
├── printer.py, mqtt.py        status off without a connection, report limits, tray merging
├── maintenance.py, print_log.py   per-model upkeep and hours
├── accessories.py, order_parts.py, order_import.py   fits, was_on, stock parts, notes
├── web.py, state.py, bambu.py     routes, model in state, messages
app/server.py          migration, no "connect" command
setup.sh, connect.sh   no printer or account questions; connect.sh removed
web/src/
├── lib/models.ts      new: per-model presentation
├── setup/Wizard.svelte  new
├── equipment/         names, drawing, products, kit, upkeep wording
├── shell/Settings.svelte, App.svelte   redo setup, offer the wizard
└── demo/              fresh start, made-up setup answers
tests/                 test_models.py, test_setup.py and additions
PRINTSHOP.md, README.md
```

**Structure Decision**: the existing layout, with one new module per side for model data and one
for the wizard.

## Order of work

1. Model data, the model in `printer.json`, migration (existing installs unchanged).
2. Wizard routes and page; remove `connect.sh` (User Story 1). It offers only the P2S until step 4.
3. P1S connection, report handling, readings (User Story 2).
4. Upkeep per model (User Story 3); then offer the P1S.
5. Equipment, drawing, order import (User Story 4).
6. Demo fresh start and playable failures (User Story 5, FR-024).
7. Restoring and stock parts (FR-021, FR-023): lowest priority.

The manual and README change with each step, not at the end.

## Before release

The owner confirms the **Confirm** rows in [research.md](./research.md), above all the P1S upkeep
list (SC-003 cannot be met without it).

## Complexity Tracking

None.
