---
description: "Tasks for Bambu Lab P1S support"
---

# Tasks: Bambu Lab P1S Support

**Input**: the documents in `specs/001-p1s-support/`

**Tests**: included, because the constitution requires them for any change in logic. Python tests
run in the container and web tests with `npm test`, both shown in [quickstart.md](./quickstart.md).

**Where to work**: the dev worktree, on `next`. A story lands on `dev` only after the owner has
tried it (`./dev-site.sh`, or `./preview.sh` for server behavior) and approved it.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: different files and no unfinished dependency, so it can be done alongside others
- **[Story]**: the user story in [spec.md](./spec.md)

## Phase 1: Setup

- [ ] T001 Run the Python tests, `npm run check` and `npm test` in `web/` to record a passing start; fix nothing unrelated
- [ ] T002 Give the owner the **Confirm** rows of `specs/001-p1s-support/research.md` to check on Bambu's pages (upkeep, box contents, screen menus, serial, hotends); record the answers there. Needed by T033, T034, T040 and T041, and by nothing before them

## Phase 2: Foundational (blocks every story)

**Goal**: the installation knows its model, and an existing P2S one notices nothing.

- [ ] T003 [P] Write `tests/test_models.py`: serial prefix to model, unsupported and unknown prefixes, and that `app/printshop/models.py` and `web/src/lib/models.ts` hold the same ids
- [ ] T004 Create `app/printshop/models.py` as in `contracts/printer-models.md`: ids, serial prefixes, known unsupported prefixes, readings, seconds between full-report requests (upkeep and box contents arrive in T033 and T040)
- [ ] T005 [P] Create `web/src/lib/models.ts` with each model's id and name, and a lookup that returns nothing for no model; add `model` to `State` in `web/src/types.ts`
- [ ] T006 [P] Write migration tests in `tests/test_setup.py` for every case under "Migration" in `data-model.md`, including that a new install gets no file and unknown fields are kept
- [ ] T007 Create `app/printshop/setup_wizard.py` with reading, saving and migrating `printer.json` (`data-model.md` `printer.json.model`, `printer.json.ip/serial/code/pin`, mode 0600); run the migration in `app/server.py` before `Library` is created
- [ ] T008 Make `app/printshop/printer.py` treat a file with a model and no connection as off, and add `model` to `app/printshop/state.py` (also for guests, with no connection detail); extend `tests/test_printer.py` and `tests/test_web.py`
- [ ] T009 [P] Record the model on each new print in `app/printshop/print_log.py` (`data-model.md` `prints.model`), with a test in `tests/test_maintenance.py`
- [ ] T010 [P] Send `model: "P2S"` from the demo's state in `web/src/demo/server.ts`

**Checkpoint**: tests pass; `./preview.sh reset` shows the same spools, equipment and upkeep as today.

## Phase 3: User Story 1 - Set up the printer in the app (P1) 🎯 MVP

**Goal**: a wizard collects the model, the connection and the optional Bambu sign-in; installing asks for none of it.

**Independent Test**: `./preview.sh fresh`, then finish the wizard for a P2S.

- [ ] T011 [US1] Write tests in `tests/test_setup.py` for every row of `contracts/http-api.md`: owner only, private addresses only, serial mismatch and unsupported serial save nothing wrong, a failed try keeps the model but no new connection, a kept code goes only to the matching certificate, no reply or log holds a secret
- [ ] T012 [US1] Add to `app/printshop/setup_wizard.py` the validation and connection try from `app/printshop/connect.py` and the rules of `POST /api/setup/printer`, including dropping a connection whose serial belongs to another model
- [ ] T013 [US1] Add Bambu email-code and sign-in steps to `app/printshop/setup_wizard.py` (at most one email a minute; `bambu.json` as in `data-model.md`; Bambu errors become messages)
- [ ] T014 [US1] Add `GET /api/setup` and the three POST routes to `app/printshop/web.py`, refusing guests
- [ ] T015 [US1] Create `web/src/setup/Wizard.svelte`: model, then that model's connection help and fields, then the Bambu step; every step skippable; starts from current choices; an empty code keeps the saved one; on a mismatch, say what was found and offer to switch
- [ ] T016 [US1] Put connection help per model (where to find IP, serial and access code, and that OrbStack needs Local Network access) in `web/src/lib/models.ts`
- [ ] T017 [US1] Open the wizard from `web/src/App.svelte` while no model is set (never for guests), and add "Set up printer again" to `web/src/shell/Settings.svelte`
- [ ] T018 [US1] Replace the "run connect.sh" card in `web/src/printer/PrinterPanel.svelte` (and `web/src/printer/Ams.svelte` if it repeats it) with one that opens the wizard
- [ ] T019 [US1] Answer the setup routes in `web/src/demo/server.ts` without sending anything, with the made-up values for wrong code, printer off and mismatch (FR-024) and their hint shown in the wizard only in the demo
- [ ] T020 [US1] Remove `connect.sh`, `app/printshop/connect.py` and the `connect` command in `app/server.py`; drop the connect step from `setup.sh`; reword messages that name `connect.sh` in `app/printshop/bambu.py` and `app/printshop/mqtt.py`
- [ ] T021 [US1] Show the owner the wizard before and after in the chat and the dev site; make their changes; land on `dev` once approved

**Checkpoint**: a new install is set up entirely in the app. This is the MVP.

## Phase 4: User Story 2 - Connect a P1S and track it (P1)

**Goal**: a P1S's spools, print and history show as a P2S's do.

**Independent Test**: the made-up P1S reports in `tests/test_printer.py`.

- [ ] T022 [US2] Write tests in `tests/test_printer.py` with made-up P1S reports: partial reports leave loaded slots loaded, an emptied slot empties, no chamber reading, an AMS without `info` causes no error, a full report is asked for at most once in 5 minutes across reconnects
- [ ] T023 [US2] Change tray merging in `app/printshop/printer.py` as under "Reports that only hold changes" in `research.md`
- [ ] T024 [US2] Move the status request's timing into `app/printshop/printer.py`, leaving `app/printshop/mqtt.py` to send it when told, and apply the model's limit, keeping what is known over a short reconnect
- [ ] T025 [US2] Leave out readings the model lacks in `app/printshop/maintenance.py` (`live_readings`) and check `web/src/equipment/care.ts` shows no gap
- [ ] T026 [US2] Confirm with a test in `tests/test_spool_sync.py` that used filament comes off the right spools from P1S-shaped AMS data, original AMS and AMS 2 Pro

**Checkpoint**: P1S reports track correctly in tests; a P2S behaves as before in `./preview.sh`.

## Phase 5: User Story 3 - Upkeep that is right for a P1S (P2)

**Goal**: P1S jobs, intervals and wording; upkeep belongs to one printer.

**Independent Test**: choose P1S and compare every job with Bambu's P1 guidance.

- [ ] T027 [US3] Write tests in `tests/test_maintenance.py`: no P1S job oils the X rods, P2S jobs unchanged, upkeep shelved and restored over P2S → P1S → P2S, hours leave out prints whose serial is another model's
- [ ] T028 [US3] Keep upkeep per model in `app/printshop/maintenance.py` (`data-model.md` `care.json.model`, `care.json.done/since`, `care.json.shelved`), switching when `app/printshop/setup_wizard.py` changes the model
- [ ] T029 [US3] Leave other models' account prints out of the hours in `app/printshop/maintenance.py` (`all_prints`)
- [ ] T030 [US3] Return the model's jobs, and no jobs when no model is set, from `app/printshop/maintenance.py`; make `mark` accept only those
- [ ] T031 [P] [US3] Name the chosen model, not the P2S, in `web/src/equipment/CareCard.svelte`, and offer the wizard in `web/src/equipment/Maintenance.svelte` when no model is set
- [ ] T032 [P] [US3] Give the demo per-model jobs in `web/src/demo/data.ts` and `web/src/demo/server.ts`
- [ ] T033 [US3] Put the P1S jobs in `app/printshop/models.py` and move the P2S ones there, using only what the owner confirmed in T002
- [ ] T034 [US3] Show the owner the P1S maintenance list in the dev site; land on `dev` once approved

**Checkpoint**: SC-003 holds for every P1S job.

## Phase 6: User Story 4 - Equipment and pictures that are a P1S (P3)

**Goal**: the desk, equipment, accessories and order import show a P1S and what fits it.

**Independent Test**: with a P1S, add the box contents and an accessory and import an order.

- [ ] T035 [P] [US4] Write tests in `tests/test_library.py` and `tests/test_orders.py`: hotends for different models stay separate and empty `fits` means P2S, box contents per model, the other-printer note names the chosen model, a "P1S combo" line is read as the printer
- [ ] T036 [US4] Add `fits` to nozzle parts and to what makes parts the same in `app/printshop/accessories.py` (`data-model.md` `parts.fits`)
- [ ] T037 [US4] Use the chosen model in `app/printshop/order_parts.py` and `app/printshop/order_import.py` for the other-printer note, `fits` and the printer row
- [ ] T038 [US4] Include `fits` when matching owned products in `web/src/equipment/bambu.ts`, with a test in `web/src/equipment/bambu.test.ts`
- [ ] T039 [US4] Name and draw the chosen model in `web/src/equipment/Setup.svelte` and `web/src/equipment/setup.ts`, offering the wizard when none is set, with a test in `web/src/equipment/equipment.test.ts`
- [ ] T040 [US4] Move box contents to `app/printshop/models.py` with the confirmed P1S list, and use the model's name in the kit's note and in `web/src/equipment/Equipment.svelte`
- [ ] T041 [US4] Offer hotends and hardware by model from `web/src/lib/models.ts` in `web/src/equipment/AddPart.svelte` and `web/src/equipment/bambu.ts`, with confirmed P1S values
- [ ] T042 [US4] Draw the P1S in `web/src/equipment/PrinterArt.svelte`, true to Bambu's photos, and show the owner before and after; land on `dev` once approved

**Checkpoint**: nothing on a P1S installation calls the printer or its parts a P2S (SC-002).

## Phase 7: User Story 5 - Try a fresh start in the demo (P3)

**Goal**: the demo can show a new install and come back.

**Independent Test**: in the dev site, start fresh, finish the wizard for each model, go back.

- [ ] T043 [US5] Add an empty state to `web/src/demo/server.ts` and `web/src/demo/data.ts`: no model, spools, projects, equipment or history; finishing the wizard shows the model and a few made-up loaded spools
- [ ] T044 [US5] Add the fresh start control and the way back in `web/src/demo/main.ts` and `web/src/demo/Welcome.svelte`, only in the demo build
- [ ] T045 [US5] Show the owner in the dev site; land on `dev` once approved

## Phase 8: Restoring and stock parts (US4, lowest priority)

**Goal**: FR-021 and FR-023. May follow the release of everything above.

- [ ] T046 [US4] Write tests in `tests/test_library.py` for "On a change from A to B" in `data-model.md`, first picks, parts removed since, and adding the rest of the box without doubling
- [ ] T047 [US4] Implement that in `app/printshop/accessories.py` (`data-model.md` `parts.was_on`), clear `was_on` when a part is put on by hand, and call it from `app/printshop/setup_wizard.py`
- [ ] T048 [US4] Keep "Add what came with the printer" reachable in `web/src/equipment/Equipment.svelte` when only the stock plate and hotend are on the board
- [ ] T049 [US4] Show the owner; land on `dev` once approved

## Phase 9: Polish

- [ ] T050 [P] Update `PRINTSHOP.md`: the wizard, models, new data fields, no `connect.sh`, project files set up for the chosen printer
- [ ] T051 [P] Update `README.md`: supported printers, that P1S is untried on hardware, setup steps
- [ ] T052 Run all of `quickstart.md`; then the owner redoes setup on their P2S and checks a print tracks
- [ ] T053 Ask the owner whether to release it as `v1.1.0`

## Dependencies

- Phase 2 before every story.
- US1 before the rest is tried by hand: the wizard is how a P1S gets chosen.
- US2 needs only Phase 2. US3 needs T012 (model changes). US4 needs Phase 2 and T015. US5 needs T019.
- Phase 8 needs US4. Phase 9 comes last.
- T002 (the owner's checks) holds back only T033, T034, T040 and T041.

## Parallel opportunities

- Phase 2: T003, T005 and T006 together; then T009 and T010.
- US1: T016 beside the server work (T012 to T014).
- US2 is separate from the wizard page, so it can run beside US1.
- US3: T031 and T032. US4: T035 beside T042.

## Implementation strategy

1. Phases 1 to 3: the wizard, useful to a P2S owner on its own.
2. US2 and US3: a P1S becomes safe to use.
3. US4 and US5: it looks right and can be tried in the demo.
4. Phase 8 if wanted, then polish and release.
