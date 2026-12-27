---
description: "Tasks for Bambu Lab A1 and AMS lite support"
---

# Tasks: Bambu Lab A1 and AMS lite Support

**Input**: the documents in `specs/002-a1-support/`

**Tests**: included, because the constitution requires them for any change in logic. The commands
are in [quickstart.md](./quickstart.md). Write each story's tests first and see them fail.

**Where to work**: the dev worktree, on `next`. What the owner can see or click is tried by them on
the dev demo (`./dev-site.sh`) and approved before it lands on `dev`, shown before and after. Each
phase passes its checks, including `npm run build:demo`, and updates the manual with it. A change
to the server also needs the owner's printshop restarted when it lands on `dev`.

**Already done**: AMS units are named by their kind on the desk (FR-015, commit `eda2fd3`).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: different files and no unfinished dependency, so it can be done alongside others
- **[Story]**: the user story in [spec.md](./spec.md)

## Phase 1: Setup

- [X] T001 Run the Python tests, `npm run check` and `npm test` in `web/` to record a passing start; fix nothing unrelated
- [ ] T002 Give the owner the **Confirm** rows of `specs/002-a1-support/research.md` to check on Bambu's pages and record the answers there. Needed by T021, T026, T033 and T041, and by nothing before them

## Phase 2: Foundational (blocks every story)

**Goal**: each model says which AMS units it takes, the A1 is described but not offered, and a P2S
or P1S installation notices nothing.

- [X] T003 [P] Extend `tests/test_models.py`: serial `039` is the A1, `030` is refused, both model files list the same `ams` for each model, "Bambu Lab A1 mini" is not an A1 to `printer_model` in `app/printshop/accessories.py`
- [X] T004 Add `ams` to every model and add the A1 (not offered, with no upkeep jobs yet) in `app/printshop/models.py`, per `data-model.md` `Model.id`, `Model.serial`, `Model.readings`, `Model.report_every`, `Model.partial`, `Model.stock`, `Model.spares` and `Model.ams`; replace `AMS_UNITS` with it
- [X] T005 Add the same ids, `ams`, `amsOnTop`, A1 hotends and demo fields to `web/src/lib/models.ts` (`data-model.md` `Model.id`, `Model.ams`, `Model.hotends`, `Model.amsOnTop`), `ModelId` to `web/src/types.ts`, an `art` value of `a1`, and empty A1 job and print lists in `web/src/demo/data.ts` and `web/src/demo/server.ts` so the type check passes
- [X] T006 Read the picked model's `ams` in `app/printshop/setup_wizard.py` (`data-model.md` `Rules`: one the model doesn't take is refused, and dropped on a mismatch) with tests in `tests/test_setup.py`; list every supported model in its messages
- [X] T007 Offer the picked model's AMS units in `web/src/setup/Wizard.svelte`, clearing a choice that no longer fits and returning to the first step after such a mismatch; word the supported models for any number of them; same in `web/src/demo/setup.ts`
- [X] T008 Match "A1" and "A1 mini" apart in `app/printshop/accessories.py` (`printer_model`)

**Checkpoint**: tests pass and nothing looks different. Lands on `dev` by itself.

## Phase 3: User Story 1 - Connect an A1 with an AMS lite and track it (P1) 🎯 MVP

**Goal**: an A1 with a lite can be set up, and its spools and print show, on the desk as the lite
stand. The A1 and the lite are drawn as themselves everywhere they're shown.

**Independent Test**: made-up A1 reports in `tests/test_printer.py`, and in the dev demo a fresh
start as an A1.

Phases 3 and 4 land on `dev` together: the A1 is never offered without its own upkeep.

### Tests

- [X] T009 [P] [US1] Add made-up A1 lite reports to `tests/test_printer.py`: only-changes reports keep loaded slots, an emptied slot empties, a lite with and without `info` (also as passed to the equipment), no humidity, temperature, drying or chamber, only the status request is sent
- [X] T010 [P] [US1] Test in `tests/test_library.py` that a picked or found lite takes boxed units off and the reverse, and that a found lite is listed as "AMS lite", using one that was wished for or ordered
- [X] T011 [P] [US1] Test in `tests/test_spool_sync.py` that hand-picked spools and used filament work with lite-shaped data
- [X] T012 [P] [US1] Test in `web/src/equipment/equipment.test.ts` that an A1 has no AMS on top, the lite stands beside it, and the space needed counts it as wide

### Implementation

- [X] T013 [US1] In `app/printshop/printer.py`, treat an A1 unit with no `info` as the lite when setup picked one, both for what the page is sent and for the units passed to `accessories.connected`, and send no humidity, temperature or drying for a lite (`data-model.md` `AmsUnit.model`, `AmsUnit.humidity`, `AmsUnit.temp`, `AmsUnit.drying`)
- [X] T014 [US1] Keep lite and boxed units from both being in use in `app/printshop/accessories.py`, in `pick_ams` and `set_up` (`data-model.md` `Rules`); same in `web/src/demo/setup.ts`
- [X] T015 [US1] Move the slot labels and "Which spool?" card out of `web/src/printer/Ams.svelte` into `web/src/printer/SlotLabel.svelte`, with no visible change
- [X] T016 [US1] Create `web/src/printer/AmsLite.svelte` as in `contracts/desk.md`, using `SlotLabel.svelte`, and show it from `web/src/printer/PrinterPanel.svelte` for a unit whose model is "AMS lite"; styles in `web/src/styles/desk.css`
- [X] T017 [US1] Play an A1 with a lite in the demo: `web/src/demo/server.ts` (lite unit, A1 serial, no chamber) and `web/src/demo/setup.ts` (mismatch hint)
- [X] T018 [US1] Draw the A1 in `web/src/equipment/PrinterArt.svelte`, true to the owner's pictures: open frame, bed in front, no logo or lettering
- [X] T019 [US1] Draw the lite stand, small, in `web/src/equipment/AmsArt.svelte`
- [X] T020 [US1] Stand every AMS beside an A1 in `web/src/equipment/setup.ts` and `web/src/equipment/Setup.svelte` (`data-model.md` `Model.amsOnTop`), sizes in `web/src/styles/equipment.css`
- [X] T021 [US1] Put the confirmed A1 connection help in `web/src/lib/models.ts`, and offer the A1 in `web/src/lib/models.ts` and `app/printshop/models.py` (on `next` only until phase 4 is done)
- [X] T022 [US1] Show the owner the desk with the lite, the A1 drawing and the Equipment tab, before and after, on a computer, a phone and the iPhone Duo poses, measured for alignment (`contracts/desk.md`); make their changes

**Checkpoint**: an A1 tracks its spools and print. This is the MVP.

## Phase 4: User Story 2 - Upkeep that is right for an A1 and an AMS lite (P2)

**Goal**: A1 and lite jobs, intervals and spares; no job for what isn't there.

**Independent Test**: choose an A1 with a lite and compare every job with `data-model.md`.

- [X] T023 [US2] Test in `tests/test_maintenance.py`: A1 jobs and no desiccant with only a lite, desiccant with a boxed unit, the lite job only with a lite, P2S and P1S lists unchanged, upkeep shelved and restored over P2S → A1 → P2S, print history and hours for a `039` serial, and a P2S no longer counting an A1's prints
- [X] T024 [US2] Filter jobs by the AMS in use in `app/printshop/maintenance.py` (`data-model.md` `Job.ams`), passing what's in use from the parts
- [X] T025 [US2] Add `ams` to the desiccant jobs of the P2S and P1S in `app/printshop/models.py` (`data-model.md` `Job.ams`)
- [X] T026 [US2] Add the A1 jobs to `app/printshop/models.py` from `data-model.md` "Upkeep job" (`Job.ams` included), with the answers from T002; a job whose interval is printshop's says so
- [X] T027 [US2] Give the demo the A1 jobs and prints in `web/src/demo/data.ts` and `web/src/demo/server.ts`, filtered the same way
- [X] T028 [US2] Describe jobs that depend on the AMS in `PRINTSHOP.md`, and that the A1 and AMS lite are supported but untried, in `PRINTSHOP.md` and `README.md` (FR-014)
- [X] T029 [US2] Show the owner the A1 upkeep list; land phases 3 and 4 on `dev` once approved

**Checkpoint**: SC-004 holds for every job.

## Phase 5: User Story 3 - An A1 and an AMS lite on the desk and in equipment (P3)

**Goal**: the accessory list and order import know an A1, a lite and what fits them.

**Independent Test**: with an A1 and lite, add the box contents and an accessory and import an
order.

Do not release without this phase: "Add accessory" would offer another printer's hardware.

### Tests

- [X] T030 [P] [US3] Test in `web/src/equipment/bambu.test.ts` what is offered for each printer and AMS (FR-016)
- [X] T031 [P] [US3] Test in `tests/test_library.py` the A1 box contents and that new spares that differ by printer keep `fits` while counting by name (`data-model.md` `parts.fits`)
- [X] T032 [P] [US3] Test in `tests/test_orders.py`: "AMS lite", "purge wiper" and "A1 combo" lines, a purge wiper kept apart from a wiping pad, the lite spares, and "A1 mini" parts flagged as another printer's

### Implementation

- [X] T033 [US3] Offer products in `web/src/equipment/bambu.ts` and `web/src/equipment/AddPart.svelte` as in `data-model.md` "What Add accessory offers", adding the purge wiper and the confirmed lite spares
- [X] T034 [US3] Stamp `fits` on new care parts that differ by printer in `app/printshop/accessories.py`, and keep it on edit (`data-model.md` `parts.fits`)
- [X] T035 [US3] In `app/printshop/order_parts.py` and `app/printshop/order_import.py`, read "purge wiper" as its own product and no longer as "Nozzle wiping pad", know the lite spares and the A1, and treat "A1 mini" as its own printer
- [X] T036 [US3] Add any new part drawing to `web/src/equipment/PartArt.svelte`
- [X] T037 [US3] Describe what "Add accessory" offers and `parts.fits` in `PRINTSHOP.md`, replacing the P2S and `P1S_HOTENDS` wording
- [X] T038 [US3] Show the owner "Add accessory" and an imported order before and after, including for a P1S and P2S; land on `dev` once approved

**Checkpoint**: an A1 installation is offered only what fits it.

## Phase 6: User Story 4 - An A1 with the other AMS units (P4)

**Goal**: an AMS, AMS 2 Pro or AMS HT through the hub works, and model changes keep every unit.

**Independent Test**: made-up reports of an A1 with an AMS 2 Pro and an HT; switch models both ways.

- [X] T039 [US4] Test in `tests/test_library.py`: a unit the new model can't take goes to storage and comes back, `connected` is cleared, and others stay (`data-model.md` `parts.was_on`, `parts.connected`)
- [X] T040 [US4] Store and restore AMS units on a model change in `app/printshop/accessories.py` (`swap_printer`; `data-model.md` `parts.was_on`, `parts.connected`); same in `web/src/demo/setup.ts`
- [X] T041 [US4] Check A1 reports of boxed units in `tests/test_printer.py`, and add the hub as an accessory name in `app/printshop/order_parts.py` if T002 gives one
- [X] T042 [US4] Show the owner an A1 with an AMS 2 Pro in the dev demo; land on `dev` once approved

## Phase 7: User Story 5 - See an A1 in the demo (P5)

**Goal**: a fresh start as an A1 shows what an A1 owner would see.

**Independent Test**: in the dev demo, start fresh, finish the wizard as an A1, go back.

- [X] T043 [US5] Make a fresh A1 start load a few made-up spools into the chosen AMS, in `web/src/demo/server.ts` and `web/src/demo/fresh.ts`, and check the way back leaves no A1 behind
- [X] T044 [US5] Show the owner; land on `dev` once approved

## Phase 8: Polish

- [X] T045 Choose an A1 in the dev demo and search `web/src/` and `app/printshop/` for "P2S" and "P1S": nothing calls an A1 another model or shows what it lacks (SC-002)
- [X] T046 [P] Read `PRINTSHOP.md` and `README.md` through for supported printers and AMS units, and whether each has been tried (FR-014)
- [X] T047 Run all of `specs/002-a1-support/quickstart.md`, and check a P2S installation is unchanged with `./preview.sh reset` (SC-005)
- [ ] T048 Ask the owner whether to release it as `v1.2.0`; if so, retake the README's screenshots first if a shown page changed

- [X] T049 Keep an AMS the printer can't take in storage however it was added, and say why (FR-018), in `app/printshop/accessories.py`, `web/src/demo/setup.ts` and `web/src/equipment/PartEditor.svelte`

## Dependencies

- Phase 2 before every story.
- US1 then US2, landing on `dev` together.
- US3, US4 and US5 need US1. US3 needs nothing from US2.
- The drawings (T018 to T020) are part of US1, so the A1 is never shown as another printer.
- US4 needs T014. US5 needs T017.
- No release between offering the A1 (T021) and the end of phase 5.
- T002 holds back only T021, T026, T033 and T041.

## Parallel opportunities

- Phase 2: T003 alongside T004.
- US1: T009, T010, T011 and T012 together; T015 and T016 beside T013 and T014; T018 and T019 beside them.
- US3: T030 to T032 together.

## Implementation strategy

1. Phase 2 alone, changing nothing anyone sees.
2. US1 and US2: an A1 is safe to pick and tracks.
3. US3: it is offered what fits.
4. US4 and US5, then polish and release.

## Phase 9: Convergence

- [X] T050 CRITICAL Add page tests for the logic that has none: the demo's model change and hand-added AMS (`fitToPrinter`, `swapPrinter` in `web/src/demo/setup.ts`), its job filtering in `web/src/demo/server.ts`, setup dropping an AMS the picked printer can't take and what it tags "Beta" (`web/src/setup/Wizard.svelte`, `web/src/lib/models.ts`), and the storage message in `web/src/equipment/PartEditor.svelte` per Constitution V (contradicts)
- [X] T051 [US3] Lay out the AMS lite in the iPhone Duo's poses, on the Home Screen app and open flat upright, as the other units are in `web/src/styles/fold.css`, `web/src/styles/home-screen.css` and `web/src/styles/projects.css`, and look at each per contracts/desk.md (missing)
- [X] T052 [US3] Keep the desk's tools and cats off the AMS lite as they are off the other units, in `web/src/desk/clutter.svelte.ts` and `web/src/desk/cats.svelte.ts` per US3/AC2 (partial)
- [X] T053 [US3] Record on an imported spare the printer its order line names, not the owner's, in `app/printshop/order_import.py` (`fit_to`, `new_accessory`), with a test in `tests/test_orders.py` per FR-017 (partial)
- [X] T054 Say on a stored AMS's card why it can't be set up, in `web/src/equipment/PartEditor.svelte` per FR-018 (partial)
- [X] T055 [P] Say in `PRINTSHOP.md` that an A1 also reports only what changed, as a P1S does, per plan: manual changes with each step (partial)
- [X] T056 [P] Record the setup screen's hub note and `beta` tags in `specs/002-a1-support/spec.md` and `data-model.md` per plan: data model (unrequested)
