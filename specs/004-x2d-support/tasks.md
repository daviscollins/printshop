---
description: "Tasks for Bambu Lab X2D support"
---

# Tasks: Bambu Lab X2D Support

**Input**: the documents in `specs/004-x2d-support/`

**Tests**: included, because the constitution requires them for any change in server or page
logic. Write each phase's tests first and see them fail. Made-up reports only, in the shapes in
`research.md`.

**Where to work**: the dev worktree (`.claude/worktrees/dev`), on `next`. What the owner can see or
click is shown before and after on the dev demo (`./dev-site.sh`) and approved before it lands on
`dev`.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: different files and no unfinished dependency, so it can be done alongside others
- **[Story]**: the user story in [spec.md](./spec.md)

## Phase 1: Setup

- [X] T001 Bring `specs/004-x2d-support/` into the dev worktree, then run the Python tests, and `npm run check` and `npm test` in `web/`, to record a passing start

## Phase 2: Foundational (blocks every story)

**Goal**: a printer's nozzles are a list, described by its model. The four printers look and
behave as before.

- [X] T002 [P] Test in `tests/test_models.py` that `models.py` and `models.ts` agree on `nozzles`, and that the four existing models have none named
- [X] T003 [P] Test in `tests/test_printer.py` that a one-nozzle report gives `printer.nozzles` with one entry, `which` "", and `live.nozzle` as before (`contracts/printer-state.md`)
- [X] T004 Add `nozzles` to every model in `app/printshop/models.py` and `web/src/lib/models.ts` (`data-model.md` `Model.nozzles`)
- [X] T005 Replace `printer.nozzle` with the `printer.nozzles` list in `app/printshop/printer.py`, `web/src/types.ts`, `web/src/equipment/Equipment.svelte` and `web/src/demo/server.ts` (`contracts/printer-state.md`)

**Checkpoint**: tests pass, nothing looks different.

## Phase 3: User Story 1 - Connect an X2D and track it (P1) 🎯 MVP

**Goal**: an X2D can be tracked: its spools, print and readings. It isn't offered in setup yet.

**Independent Test**: made-up X2D reports in `tests/test_printer.py`, with `model` `X2D` saved.

- [X] T006 [P] [US1] Test in `tests/test_setup.py` and `tests/test_models.py`: a `20P` serial is an X2D, another pick is corrected, and it takes no AMS lite
- [X] T007 [P] [US1] Test in `tests/test_printer.py`: slots and print progress of an X2D with an AMS 2 Pro and an AMS HT, and a `device` report holding only `extruder` keeps `nozzle`
- [X] T008 [US1] Add the X2D to `app/printshop/models.py`, `offered` false, with an empty job list for now (`data-model.md` `Model.id`, `Model.serial`, `Model.offered`, `Model.readings`, `Model.report_every`, `Model.partial`, `Model.ams`, `Model.hotends`, `Model.bed`, `Model.family`, `Model.stock`, `Model.spares`)
- [X] T009 [US1] Add it to `web/src/lib/models.ts` and `web/src/types.ts`: the P2S's hotends and connection help, beta tag, `art` "x2d" (`data-model.md` `Model.id`, `Model.offered`, `Model.ams`, `Model.amsOnTop`, `Model.hotends`)
- [X] T010 [US1] Merge `device` one level deep in `merge_report` in `app/printshop/printer.py` (`research.md` "Full and changed-only reports")
- [X] T011 [US1] Draw the X2D in `web/src/equipment/PrinterArt.svelte`: the P2S's shape and screen, darker grey and darker glass, no lettering; position its overlays in `web/src/styles/equipment.css`

**Checkpoint**: an X2D's spools and print are tracked.

## Phase 4: User Story 2 - See both nozzles (P2)

**Goal**: both nozzles' size, material and temperature, and what each AMS feeds.

**Independent Test**: reports with a different nozzle on each side and an AMS on each.

- [X] T012 [P] [US2] Test in `tests/test_printer.py`: id 1 is main and 0 auxiliary; type codes and temperatures are decoded; a missing nozzle is left out; top-level readings are ignored; `feeds` for ids 0, 1, `0xE` with and without the switch bit, and no `info`
- [X] T013 [P] [US2] Test the panel's readings, main and auxiliary, in `web/src/equipment/equipment.test.ts`
- [X] T014 [US2] Read `device.nozzle` and `device.extruder` into `printer.nozzles`, main first, in `app/printshop/printer.py` (`research.md` "Nozzle readings", `contracts/printer-state.md` `printer.nozzles`)
- [X] T015 [US2] Send `live.main` and `live.auxiliary` for a two-nozzle model from `live_readings` in `app/printshop/maintenance.py` (`contracts/printer-state.md` `printer.live`)
- [X] T016 [US2] Set each unit's `feeds` in `view_unit` in `app/printshop/printer.py`, from its `info` and the report's `aux` (`research.md` "Which nozzle an AMS feeds", `contracts/printer-state.md` `printer.units[].feeds`)
- [X] T017 [US2] Show them: types in `web/src/types.ts`, "Main nozzle" and "Aux nozzle" readings in `web/src/equipment/care.ts`, both nozzles on the "On the printer now" line in `web/src/equipment/Equipment.svelte`, and what each AMS feeds in `web/src/printer/Ams.svelte`
- [X] T018 [US2] Show the owner the panel, AMS labels, Equipment line and drawing, before and after, on a computer and a phone

**Checkpoint**: nothing names one nozzle's details as the other's.

## Phase 5: User Story 3 - Equipment and upkeep that fit (P3)

**Goal**: two hotends, the X2D's box, accessories, orders and jobs. Then it's offered.

**Independent Test**: add its box, fit two hotends, import an order, switch to a P2S and back.

- [X] T019 [P] [US3] Test in `tests/test_library.py`: two hotends stay on, a third takes off the oldest, one entry of several fills both, P2S to X2D and back, and the starter kit gives two cutters in one entry and three hotends, adding nothing twice
- [X] T020 [P] [US3] Test in `tests/test_maintenance.py` the X2D's jobs, the hours-based two, and that its prints count for no other printer
- [X] T021 [P] [US3] Test in `tests/test_orders.py` "H2/P2S/X2D" hotends on an X2D, "Purge Wiper - X2D" on a P2S and an X2D, "Flow blocker" and "Filament Track Switch"
- [X] T022 [P] [US3] Test in `web/src/equipment/bambu.test.ts` what "Add accessory" offers an X2D
- [X] T023 [US3] In `app/printshop/accessories.py`: keep as many hotends on as the model has nozzles, record when each was put on, set extra ones aside on a change of printer, and count a spare listed twice in one entry (`data-model.md` `parts.on_at`, `Model.nozzles`, `Model.spares`, `Model.stock`)
- [X] T024 [US3] Same on the page: `web/src/demo/setup.ts`, `web/src/demo/server.ts`, and "Two on the printer" in `web/src/equipment/parts.ts` and `web/src/equipment/Equipment.svelte` (`data-model.md` `parts.on_at`)
- [X] T025 [US3] Add the X2D's jobs to `app/printshop/models.py`, from `data-model.md` "Upkeep jobs" and `bambu-notes.md`, with the P2S's intervals by hours for `xy` and `z`
- [X] T026 [US3] Offer the X2D its products in `web/src/equipment/bambu.ts` (SuperTack, Engineering plate, Air filter, Purge wiper, Flow blocker), and add "Flow blocker" and "Filament Track Switch" to `app/printshop/order_parts.py`; record "Purge wiper" per printer as now
- [X] T027 [US3] Set `offered` true in `app/printshop/models.py` and `web/src/lib/models.ts`, and test in `tests/test_setup.py` that the wizard takes it (`data-model.md` `Model.offered`)
- [X] T028 [US3] Show the owner setup, two hotends, "Add accessory" and upkeep

**Checkpoint**: an X2D owner can set up and use everything.

## Phase 6: User Story 4 - See an X2D in the demo (P4)

**Independent Test**: in the demo, start fresh, finish the wizard as an X2D, and go back.

- [X] T029 [US4] Test in `web/src/demo/setup.test.ts` a fresh start as an X2D and the way back
- [X] T030 [US4] Play it in the demo: two nozzles, the picked AMS on main and an AMS HT on auxiliary in `web/src/demo/server.ts`, jobs in `web/src/demo/data.ts`, job filtering in `web/src/demo/setup.ts`
- [X] T031 [US4] Show the owner; land on `dev` once approved

## Phase 7: Polish

- [X] T032 Name the X2D, in beta, in `README.md`, and describe two nozzles and hotends in `PRINTSHOP.md` (FR-012)
- [X] T033 Search `web/src/` and `app/printshop/` for places that still take a printer to have one nozzle, and run `specs/004-x2d-support/quickstart.md`
- [ ] T034 Check a P2S installation is unchanged with `./preview.sh reset` (SC-004)
- [ ] T035 Ask the owner whether to release it as `v1.4.0`

## Dependencies

- Phase 2 before everything.
- US1, then US2, then US3, which turns the X2D on. US4 last, as it needs all three.
- Nothing with the X2D offered lands on `dev` without its jobs.

## Parallel opportunities

- Phase 2: T002 and T003.
- US1: T006 and T007; T011 beside T008 to T010.
- US2: T012 and T013.
- US3: T019, T020, T021 and T022.

## Implementation strategy

1. Phase 2 can land by itself: nothing new shows.
2. US1 and US2: tracking, tried in tests, still not offered.
3. US3 turns it on. US4 and polish, then release.
