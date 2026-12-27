---
description: "Tasks for Bambu Lab P1S support"
---

# Tasks: Bambu Lab P1S Support

**Input**: the documents in `specs/001-p1s-support/`

**Tests**: included, because the constitution requires them for any change in logic. Python tests
run in the container and web tests with `npm test`, both shown in [quickstart.md](./quickstart.md).

**Where to work**: the dev worktree, on `next`. Each phase that changes the app lands on `dev`
only after what the owner
can see or click has been tried by them on the dev demo (`./dev-site.sh`) and approved. Its checks, including `npm run build:demo`, pass first, and its manual changes land
with it.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: different files and no unfinished dependency, so it can be done alongside others
- **[Story]**: the user story in [spec.md](./spec.md)

## Phase 1: Setup

- [X] T001 Run the Python tests, `npm run check` and `npm test` in `web/` to record a passing start; fix nothing unrelated
- [X] T002 Give the owner the **Confirm** rows of `specs/001-p1s-support/research.md` to check on Bambu's pages (upkeep, box contents, screen menus, serial, hotends, appearance); record the answers there. Needed by T035, T042, T052, T053 and T054, and by nothing before them

## Phase 2: Foundational (blocks every story)

**Goal**: the installation knows its model, and an existing P2S one notices nothing.

- [X] T003 [P] Write `tests/test_models.py`: serial prefix to model, unsupported, unknown and not-yet-offered prefixes, and that `app/printshop/models.py` and `web/src/lib/models.ts` hold the same ids
- [X] T004 Create `app/printshop/models.py` as in `contracts/printer-models.md`: ids, serial prefixes, known unsupported prefixes, whether the model is offered yet (P1S: no), readings, seconds between full-report requests (upkeep and box contents arrive in T034 and T052)
- [X] T005 [P] Create `web/src/lib/models.ts` with each model's id, name and whether it is offered, and a lookup that returns nothing for no model; add `model` to `State` in `web/src/types.ts`
- [X] T006 [P] Write migration tests in `tests/test_setup.py` for every case under "Migration" in `data-model.md`, including that a new install gets no file and unknown fields are kept
- [X] T007 Create `app/printshop/setup_wizard.py` with reading, saving and migrating `printer.json` (`data-model.md` `printer.json.model`, `printer.json.ip/serial/code/pin`, mode 0600); run the migration in `app/server.py` before `Library` is created
- [X] T008 Make `app/printshop/printer.py` treat a file with a model and no connection as off, and add `model` to `app/printshop/state.py` (also for guests, with no connection detail); extend `tests/test_printer.py` and `tests/test_web.py`
- [X] T009 [P] Record the model on each new print in `app/printshop/print_log.py` (`data-model.md` `prints.model`), with a test in `tests/test_maintenance.py`
- [X] T010 [P] Keep the chosen model in the demo's memory, P2S to begin with, and send it as `model` from `web/src/demo/server.ts`
- [X] T011 Describe the model in `printer.json`, the migration and `prints.model` in `PRINTSHOP.md`
- [X] T012 Have the owner check that `./preview.sh reset` shows the same spools, equipment and upkeep as today; land on `dev` once approved

**Checkpoint**: tests pass and nothing looks different.

## Phase 3: User Story 1 - Set up the printer in the app (P1) 🎯 MVP

**Goal**: a wizard collects the model, the connection and the optional Bambu sign-in; installing asks for none of it. Until phase 5 is done it offers only the P2S, so no P1S owner is shown P2S upkeep.

**Independent Test**: `./preview.sh fresh`, then finish the wizard for a P2S.

- [X] T013 [US1] Write tests in `tests/test_setup.py` for every row of `contracts/http-api.md`: owner only, private addresses only, serial mismatch and unsupported serial save nothing wrong, a model not yet offered is refused, a failed try keeps the model but no new connection, a kept code goes only to the matching certificate, no reply or log holds a secret
- [X] T014 [US1] Add to `app/printshop/setup_wizard.py` the validation and connection try from `app/printshop/connect.py` and the rules of `POST /api/setup/printer`, including dropping a connection whose serial belongs to another model
- [X] T015 [US1] Add Bambu email-code and sign-in steps to `app/printshop/setup_wizard.py` (at most one email a minute; save `data-model.md` `bambu.json.token` and `bambu.json.saved`, never the address or code; Bambu errors become messages)
- [X] T016 [US1] Add `GET /api/setup` and the three POST routes to `app/printshop/web.py`, refusing guests
- [X] T017 [US1] Create `web/src/setup/Wizard.svelte`: the offered models, then that model's connection help and fields, then the Bambu step; every step skippable; starts from current choices; an empty code keeps the saved one; on a mismatch, say what was found and offer to switch when that model is offered
- [X] T018 [US1] Put the P2S connection help (where to find IP, serial and access code, and that OrbStack needs Local Network access) in `web/src/lib/models.ts`
- [X] T019 [US1] Open the wizard from `web/src/App.svelte` while no model is set (never for guests), and add "Set up printer again" to `web/src/shell/Settings.svelte`
- [X] T020 [US1] Replace the "run connect.sh" card in `web/src/printer/PrinterPanel.svelte` with one that opens the wizard
- [X] T021 [US1] While no model is set, show no model's content and offer the wizard instead: upkeep (`app/printshop/maintenance.py`, `web/src/equipment/Maintenance.svelte`), the desk label (`web/src/equipment/Setup.svelte`), the starter kit (`web/src/equipment/Equipment.svelte`, `app/printshop/accessories.py`) and the hardware list (`web/src/equipment/AddPart.svelte`), with tests in `tests/test_maintenance.py` and `tests/test_library.py`
- [X] T022 [US1] Answer the setup routes in `web/src/demo/server.ts` without sending anything, saving the picked model, with the made-up values for wrong code, printer off and mismatch (FR-024) and their hint shown in the wizard only in the demo
- [X] T023 [US1] Remove `connect.sh`, `app/printshop/connect.py` and the `connect` command in `app/server.py`; drop the connect step from `setup.sh`; reword messages that name `connect.sh` in `app/printshop/bambu.py`, `app/printshop/mqtt.py` and `app/printshop/printer.py`
- [X] T024 [US1] Replace `connect.sh` with the wizard in `PRINTSHOP.md` and `README.md`
- [X] T025 [US1] Show the owner the wizard before and after in the chat and the dev site; make their changes; land on `dev` once approved

**Checkpoint**: a new install is set up entirely in the app. This is the MVP.

## Phase 4: User Story 2 - Connect a P1S and track it (P1)

**Goal**: a P1S's spools, print and history show as a P2S's do.

**Independent Test**: the made-up P1S reports in `tests/test_printer.py`.

- [X] T026 [US2] Write tests in `tests/test_printer.py` with made-up P1S reports: partial reports leave loaded slots loaded, an emptied slot empties, no chamber reading, an AMS without `info` causes no error, a full report is asked for at most once in 5 minutes across reconnects
- [X] T027 [US2] Test in `tests/test_printer.py` that the only message ever published to either model is the status request (FR-010)
- [X] T028 [US2] Change tray merging in `app/printshop/printer.py` as under "Reports that only hold changes" in `research.md`
- [X] T029 [US2] Move the status request's timing into `app/printshop/printer.py`, leaving `app/printshop/mqtt.py` to send it when told, and apply the model's limit, keeping what is known over a short reconnect
- [X] T030 [US2] Leave out readings the model lacks in `app/printshop/maintenance.py` (`live_readings`) and check `web/src/equipment/care.ts` shows no gap
- [X] T031 [US2] Confirm with a test in `tests/test_spool_sync.py` that used filament comes off the right spools from P1S-shaped AMS data, original AMS and AMS 2 Pro
- [X] T032 [US2] Describe partial reports and the request limit in `PRINTSHOP.md`
- [X] T033 [US2] Have the owner check that their P2S still tracks in `./preview.sh`; land on `dev` once approved

**Checkpoint**: P1S reports track correctly in tests; a P2S behaves as before.

## Phase 5: User Story 3 - Upkeep that is right for a P1S (P2)

**Goal**: P1S jobs, intervals and wording; upkeep belongs to one printer; then P1S can be picked.

**Independent Test**: choose P1S and compare every job with Bambu's P1 guidance.

- [X] T034 [US3] Move the P2S upkeep jobs and axis intervals into `app/printshop/models.py`, with `app/printshop/maintenance.py` reading them from there and no change in behavior
- [X] T035 [US3] Add the P1S jobs to `app/printshop/models.py`, using only what the owner confirmed in T002
- [X] T036 [US3] Write tests in `tests/test_maintenance.py`: no P1S job oils the X rods, P2S jobs unchanged, upkeep shelved and restored over P2S → P1S → P2S, hours leave out prints whose serial is another model's
- [X] T037 [US3] Keep upkeep per model in `app/printshop/maintenance.py` (`data-model.md` `care.json.model`, `care.json.done/since`, `care.json.shelved`), switching when `app/printshop/setup_wizard.py` changes the model
- [X] T038 [US3] Leave other models' account prints out of the hours in `app/printshop/maintenance.py` (`all_prints`)
- [X] T039 [US3] Return the chosen model's jobs from `app/printshop/maintenance.py`; make `mark` accept only those
- [X] T040 [P] [US3] Name the chosen model, not the P2S, in `web/src/equipment/CareCard.svelte`
- [X] T041 [P] [US3] Give the demo per-model jobs in `web/src/demo/data.ts` and `web/src/demo/server.ts`
- [X] T042 [US3] Add the confirmed P1S connection help to `web/src/lib/models.ts`
- [X] T043 [US3] Offer the P1S in `app/printshop/models.py` and `web/src/lib/models.ts`
- [X] T044 [US3] Say in `PRINTSHOP.md` and `README.md` that the P1S is supported and untried on hardware, and how upkeep is kept per printer
- [X] T045 [US3] Show the owner the P1S choice and maintenance list in the dev site; land on `dev` once approved

**Checkpoint**: SC-003 holds for every P1S job.

## Phase 6: User Story 4 - Equipment and pictures that are a P1S (P3)

**Goal**: the desk, equipment, accessories and order import show a P1S and what fits it.

**Independent Test**: with a P1S, add the box contents and an accessory and import an order.

- [X] T046 [P] [US4] Write tests in `tests/test_library.py` and `tests/test_orders.py`: a model change swaps the printer entry and deletes nothing, hotends for different models stay separate and empty `fits` means P2S, box contents per model, the other-printer note names the chosen model, a "P1S combo" line is read as the printer
- [X] T047 [US4] On a model change, take the old printer's entry off (`data-model.md` `parts.was_on`) and add or reuse the new one in `app/printshop/accessories.py`, called from `app/printshop/setup_wizard.py`
- [X] T048 [US4] Add `fits` to nozzle parts and to what makes parts the same in `app/printshop/accessories.py` (`data-model.md` `parts.fits`)
- [X] T049 [US4] Use the chosen model in `app/printshop/order_parts.py` and `app/printshop/order_import.py` for the other-printer note, `fits` and the printer row
- [X] T050 [US4] Include `fits` when matching owned products in `web/src/equipment/bambu.ts`, with a test in `web/src/equipment/bambu.test.ts`
- [X] T051 [US4] Name and draw the chosen model in `web/src/equipment/Setup.svelte` and `web/src/equipment/setup.ts`, with a test in `web/src/equipment/equipment.test.ts`
- [X] T052 [US4] Move box contents to `app/printshop/models.py` with the confirmed P1S list, and use the model's name in the kit's note and in `web/src/equipment/Equipment.svelte`
- [X] T053 [US4] Offer hotends and hardware by model from `web/src/lib/models.ts` in `web/src/equipment/AddPart.svelte` and `web/src/equipment/bambu.ts`, with confirmed P1S values
- [X] T054 [US4] Draw the P1S in `web/src/equipment/PrinterArt.svelte`, true to Bambu's photos
- [X] T055 [US4] Describe `parts.fits`, the printer swap and box contents per model in `PRINTSHOP.md`
- [X] T056 [US4] Show the owner the desk, drawing and Equipment tab before and after; land on `dev` once approved

**Checkpoint**: the desk and Equipment tab of a P1S installation show a P1S.

## Phase 7: User Story 5 - Try a fresh start in the demo (P3)

**Goal**: the demo can show a new install and come back.

**Independent Test**: in the dev site, start fresh, finish the wizard for each model, go back.

- [X] T057 [US5] Add an empty state to `web/src/demo/server.ts` and `web/src/demo/data.ts`: no model, spools, projects, equipment or history; finishing the wizard shows the model and a few made-up loaded spools
- [X] T058 [US5] Add the fresh start control and the way back in `web/src/demo/main.ts` and `web/src/demo/Welcome.svelte`, only in the demo build
- [X] T059 [US5] Show the owner in the dev site; land on `dev` once approved

## Phase 8: Restoring and stock parts (US4, lowest priority)

**Goal**: the rest of FR-021, and FR-023. May follow the release of everything above.

- [X] T060 [US4] Write tests in `tests/test_library.py` for "On a change from A to B" in `data-model.md`, first picks, parts removed since, and adding the rest of the box without doubling
- [X] T061 [US4] Extend the swap in `app/printshop/accessories.py` to plates and hotends and stock parts (`data-model.md` `parts.was_on`), and clear `was_on` when a part is put on by hand
- [X] T062 [US4] Keep "Add what came with the printer" reachable in `web/src/equipment/Equipment.svelte` when only the stock plate and hotend are on the board
- [X] T063 [US4] Describe restoring and stock parts in `PRINTSHOP.md`
- [X] T064 [US4] Show the owner; land on `dev` once approved

- [X] T069 [US1] Ask which AMS there is in the wizard and list it as set up (FR-025), in `app/printshop/setup_wizard.py`, `app/printshop/accessories.py` and `web/src/setup/Wizard.svelte`

## Phase 9: Polish

- [X] T065 Choose P1S in the dev site and search `web/src/` and `app/printshop/` for "P2S": no screen or message may call the P1S or its parts a P2S (SC-002)
- [X] T066 [P] Read `PRINTSHOP.md` and `README.md` through for supported printers, whether each has been tried, and project files set up for the chosen printer (FR-011)
- [X] T067 Run all of `quickstart.md` on the dev demo and in the tests
- [ ] T068 Ask the owner whether to release it as `v1.1.0`

## Dependencies

- Phase 2 before every story.
- US1 before the others are tried by hand: the wizard is how a model gets chosen.
- US2 needs only Phase 2. US3 needs US2 and T014. US4 needs US3. US5 needs T022.
- Do not release between offering the P1S (T043) and phase 6: the desk would still show a P2S.
- Phase 8 needs US4. Phase 9 comes last.
- T002 (the owner's checks) holds back only T035, T042, T052, T053 and T054.

## Parallel opportunities

- Phase 2: T003, T005 and T006 together; then T009 and T010.
- US1: T018 beside the server work (T014 to T016).
- US2 is separate from the wizard page, so it can run beside US1.
- US3: T040 and T041.

## Implementation strategy

1. Phases 1 to 3: the wizard, useful to a P2S owner on its own, with the P1S not yet offered.
2. US2 and US3: a P1S becomes safe to pick.
3. US4 and US5: it looks right and can be tried in the demo.
4. Phase 8 if wanted, then polish and release.

## Phase 10: Convergence

- [ ] T070 [US1] Never leave the mismatched model saved: when the serial number shows another model than the one picked, save the matching one or none, even if the owner then skips or closes the wizard (`web/src/setup/Wizard.svelte`, `app/printshop/setup_wizard.py`, `web/src/demo/server.ts`), with a test per Edge Cases "evidently not the model that was picked" and FR-022 (contradicts)
- [ ] T071 [US4] Draw no model's printer when none is picked or a stored printer's model can't be told, instead of falling back to the P2S in `web/src/equipment/PrinterArt.svelte` and `web/src/equipment/Setup.svelte` per FR-018 and US1/AC5 (partial)
- [ ] T072 [US4] Describe per model what is still decided by comparing with "P1S" or "P2S": drawing, hotends and their wording in `web/src/lib/models.ts`, and the demo's hotend material, spares, readings and serial prefixes, in `web/src/equipment/` and `web/src/demo/` per FR-017 (partial)
- [ ] T073 [US4] Add stock parts only the first time a model is used, so a plate or hotend since removed stays off when switching back (`app/printshop/accessories.py`, `web/src/demo/setup.ts`) per Edge Cases "switches back to an earlier model" and FR-023 (contradicts)
- [ ] T074 [US2] Ask a P1S for its full status once, not by the wizard's try and again seconds later by `app/printshop/printer.py`, keeping to one in 5 minutes per plan: research "Reports that only hold changes" (partial)
- [ ] T075 [US4] Take a printer entry whose name gives no model out of use on a change of model, as the other model's is (`app/printshop/accessories.py`) per FR-021 (partial)
- [ ] T076 [US1] When the AMS picked is listed as on the way or wished for, set that entry up instead of adding a second one (`app/printshop/accessories.py` `pick_ams`) per FR-025 (partial)
- [ ] T077 [US3] Mark in the P1S list which reminder intervals are printshop's own rather than Bambu's (`app/printshop/models.py`, `web/src/demo/data.ts`) per SC-003 (partial)
- [ ] T078 [US1] Say on the wizard's first step that only the P2S and P1S are supported (`web/src/setup/Wizard.svelte`) per Edge Cases "neither a P2S nor a P1S" (partial)
- [ ] T079 Describe the AMS choice and the stock parts in `specs/001-p1s-support/contracts/http-api.md` and `specs/001-p1s-support/data-model.md` per plan: contracts and data model (partial)
