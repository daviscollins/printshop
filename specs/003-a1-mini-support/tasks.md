---
description: "Tasks for Bambu Lab A1 mini support"
---

# Tasks: Bambu Lab A1 mini Support

**Input**: the documents in `specs/003-a1-mini-support/`

**Tests**: included, because the constitution requires them for any change in server or page
logic. Write each phase's tests first and see them fail.

**Where to work**: the dev worktree, on `next`. What the owner can see or click is tried by them on
the dev demo (`./dev-site.sh`) and approved before it lands on `dev`, shown before and after.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: different files and no unfinished dependency, so it can be done alongside others
- **[Story]**: the user story in [spec.md](./spec.md)

## Phase 1: Setup

- [X] T001 Run the Python tests, `npm run check` and `npm test` in `web/` to record a passing start

## Phase 2: Foundational (blocks every story)

**Goal**: names, hotends and plate sizes no longer assume what the mini breaks. The P2S, P1S and
A1 behave as before.

- [X] T002 [P] Test in `tests/test_models.py` that `printer_model` in `app/printshop/accessories.py` finds "A1 mini" and "A1mini" as the mini and never as the A1, and that `models.ts` and `models.py` agree on `hotends` and `bed`
- [X] T003 [P] Test in `tests/test_library.py`: a plate without `bed` counts as 256 mm, plates of two sizes stay apart, one of the wrong size can't be put on, and hotends stay on between models sharing a group
- [X] T004 [P] Add page tests in `web/src/lib/models.test.ts`, `web/src/equipment/bambu.test.ts` and `web/src/demo/setup.test.ts` for the same name, hotend and plate rules
- [X] T005 Add `hotends`, `bed` and `family` to every model in `app/printshop/models.py`, and `hotends` and `bed` in `web/src/lib/models.ts`, with a `printerNamed(name)` helper there (`data-model.md` `Model.hotends`, `Model.bed`, `Model.family`)
- [X] T006 In `app/printshop/accessories.py`: match names whole, stamp a hotend's `fits` with the group, keep hotends on across a shared group, record `bed` on a plate and count it in `identity`, and keep a wrong-sized plate off (`data-model.md` `parts.bed`, `parts.fits`, "Rules")
- [X] T007 Same on the page: `web/src/demo/setup.ts` and `web/src/equipment/Setup.svelte` use `printerNamed`; `web/src/equipment/bambu.ts` and `web/src/equipment/Equipment.svelte` compare hotends by group and plates by bed; `web/src/equipment/parts.ts` says "180 mm" on such a plate (`data-model.md` `parts.bed`)
- [X] T008 Use `family` for the other-printer note and `fits` in `app/printshop/order_import.py`, with "A1 series" meaning both in `app/printshop/order_parts.py`; record an imported plate's `bed`; test in `tests/test_orders.py`

**Checkpoint**: tests pass, nothing looks different.

## Phase 3: The two A1 fixes (FR-012, FR-013)

- [X] T009 Test in `tests/test_library.py` the A1's starter kit with and without an AMS lite listed, and that nothing on the board is doubled
- [X] T010 Give the A1 its full box in `app/printshop/models.py` and `web/src/lib/models.ts`, adding the spare cutter with a lite in `app/printshop/accessories.py` and the demo (`data-model.md` `Model.spares`)
- [X] T011 Take the tube lengths out of the `litetubes` job in `app/printshop/models.py`

**Checkpoint**: an A1 owner adding the box gets all of it.

## Phase 4: User Story 1 - Connect an A1 mini and track it (P1) 🎯 MVP

**Goal**: a mini can be set up and tracked, with its own upkeep and drawing.

**Independent Test**: made-up reports in `tests/test_printer.py`; a fresh start as a mini in the demo.

- [X] T012 [P] [US1] Test in `tests/test_printer.py` and `tests/test_setup.py`: `030` is a mini, the wrong pick is corrected, reports hold only changes, no chamber
- [X] T013 [P] [US1] Test in `tests/test_maintenance.py` the mini's jobs with a lite and with a boxed AMS, and that its prints count for no other printer
- [X] T014 [US1] Add the mini to `app/printshop/models.py` with its jobs from `data-model.md` "Upkeep jobs", taking `030` out of `UNSUPPORTED` (`data-model.md` `Model.id`, `Model.serial`, `Model.ams`, `Model.stock`, `Model.spares`)
- [X] T015 [US1] Add it to `web/src/lib/models.ts` and `web/src/types.ts` with its help, hub note, beta tag and `art` (`data-model.md` `Model.id`, `Model.amsOnTop`)
- [X] T016 [US1] Play it in the demo: jobs in `web/src/demo/data.ts`, job filtering in `web/src/demo/setup.ts`, serial and readings in `web/src/demo/server.ts`
- [X] T017 [US1] Draw the mini in `web/src/equipment/PrinterArt.svelte`, true to the owner's pictures: one upright on the right, arm to the left, screen at the base's front right, no lettering; position its overlays in `web/src/styles/equipment.css`
- [X] T018 [US1] Show the owner the drawing, setup and upkeep, on a computer and a phone

**Checkpoint**: a mini tracks its spools and print.

## Phase 5: User Story 2 - Only what fits a mini (P2)

**Goal**: accessories, box and orders follow the mini.

**Independent Test**: add its box, a plate and a wiper, import an order, switch to an A1 and back.

- [X] T019 [P] [US2] Test what is offered for a mini in `web/src/equipment/bambu.test.ts`, and its starter kit in `tests/test_library.py`
- [X] T020 [US2] Offer products as in `data-model.md` "What Add accessory offers the mini" in `web/src/equipment/bambu.ts`
- [X] T021 [US2] Test in `tests/test_orders.py` "A1 mini" lines on a mini and on an A1, and add any product name the mini needs in `app/printshop/order_parts.py`
- [X] T022 [US2] Show the owner "Add accessory"

## Phase 6: User Story 3 - See an A1 mini in the demo (P3)

- [X] T023 [US3] Check a fresh start as a mini and the way back in the demo, fixing `web/src/demo/server.ts` if anything is left behind
- [X] T024 [US3] Show the owner; land on `dev` once approved

## Phase 7: Polish

- [X] T025 Name the A1 mini, in beta, and drop "A1 mini isn't supported" in `README.md` and `PRINTSHOP.md` (FR-011)
- [X] T026 Search `web/src/` and `app/printshop/` for places that take "A1" to mean the mini too or not at all, and run `specs/003-a1-mini-support/quickstart.md`
- [X] T027 Check a P2S installation is unchanged with `./preview.sh reset` (SC-004)
- [ ] T028 Ask the owner whether to release it as `v1.3.0`

## Dependencies

- Phase 2 before everything. Phase 3 needs only Phase 2.
- US1 before US2 and US3.
- Nothing with the mini offered lands on `dev` without its jobs and drawing.

## Parallel opportunities

- Phase 2: T002, T003 and T004 together.
- US1: T012 and T013 together; T017 beside T014 to T016.

## Implementation strategy

1. Phases 2 and 3 can land by themselves: nothing new shows except the A1 fixes.
2. US1: the mini, usable.
3. US2 and US3, then polish and release.
