---
description: "Tasks for filament usage and finished rolls"
---

# Tasks: Filament Usage and Finished Rolls

**Input**: the documents in `specs/006-filament-usage/`

**Tests**: included, because the constitution requires them for any change in server or page logic. Write each phase's
tests first and see them fail. Made-up data and reports only.

**Where to work**: the dev worktree (`.claude/worktrees/dev`), on `next`. Each visible change is shown as a picture
before its page code, tried on the dev demo (`./dev-site.sh`) and approved before it lands on `dev`.

**Order**: User Story 2 is built before User Story 1 (plan.md): a roll is running out now. The labels keep spec.md's
numbers.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: different files and no unfinished dependency, so it can be done alongside others
- **[Story]**: the user story in [spec.md](./spec.md)

## Phase 1: Setup

- [X] T001 Bring `specs/006-filament-usage/` into the dev worktree, then run the Python tests, and `npm run check` and `npm test` in `web/`, to record a passing start

## Phase 2: Foundational (blocks every story)

**Goal**: printshop knows which spool is feeding a print, and keeps every print.

- [X] T002 [P] Test in `tests/test_printer.py`: `ams.tray_now` gives the feeding slot (254 and 255 none), survives a partial report, and on two nozzles comes from `device.extruder.info[].snow` or is none (`research.md` 2)
- [X] T003 [P] Test in `tests/test_projects.py`: a print notes `fed`, `rolls` and `ran_out` as in `research.md` 3, keeps them over a restart, and the log keeps more than 500 prints (`data-model.md` `Print.fed`, `Print.rolls`, `Print.ran_out`)
- [X] T004 Read the feeding slots in `app/printshop/printer.py` and mark each slot `feeding` and each spool `in_print` in `app/printshop/state.py` (`contracts/usage-api.md`)
- [X] T005 Note `Print.fed`, `Print.rolls` and `Print.ran_out` in `app/printshop/print_log.py` and remove the `MOST_PRINTS` trimming (`data-model.md` `Print.fed`, `Print.rolls`, `Print.ran_out`)
- [X] T006 Add `in_print`, `finished` and `empty` to the spool and `feeding` to the slot in `web/src/types.ts` and give the made-up printer a feeding slot in `web/src/demo/data.ts`

**Checkpoint**: tests pass, nothing looks different.

## Phase 2b: User Story 5 - Jump to a demo scenario (P1)

**Goal**: any of this feature's moments, one tap away in the demo. Each later phase adds its scenario.

**Independent test**: pick each from a freshly loaded demo, then reload.

- [X] T055 [US5] Show the owner a picture of the demo's scenario picker (saved in `specs/006-filament-usage/mockups/finishing.js`), and get approval
- [X] T056 [US5] Test in `web/src/demo/scenarios.test.ts` that each scenario makes its state and leaves nothing behind, then make `web/src/demo/scenarios.ts` (empty roll, low roll printing, 0 g roll printing, winning finish; each with a link that skips the welcome)
- [X] T057 [US5] Add the picker in `web/src/demo/` only, wired in `web/src/demo/main.ts`, and check the real build holds none of it

## Phase 3: User Story 2 - Finish a roll (P1) 🎯 MVP

**Goal**: an empty roll is noticed, asked about, finished or kept, and can be reopened.

**Independent test**: run a made-up roll to 0 g and take it out; answer both ways; reopen.

### Tests

- [X] T007 [P] [US2] Test in `tests/test_library.py`: finish and reopen, the `more` and `coming` counts, a date when Status is set to Finished, `empty` cleared by a weight above 0, and nothing changed for a roll already finished without a date (`data-model.md` `Spool.finished`, `Spool.empty`)
- [X] T008 [P] [US2] Test in `tests/test_spool_sync.py`: neither sync finishes or reopens a roll, a hand weight survives, a run-out sets `empty`, and only a `gone` roll put back with filament reopens (`data-model.md` `Spool.gone`)
- [X] T009 [P] [US2] Test in `tests/test_web.py`: `/api/spool/finish` and `/api/spool/reopen` are refused to guests
- [X] T010 [P] [US2] Test in `web/src/filament/spools.test.ts`: which rolls read empty (`data-model.md`, "Reads empty"), and that finished rolls aren't on hand or low

### Server

- [X] T011 [US2] Add finish and reopen, and stamp `finished` on a Status change, in `app/printshop/library.py` (`data-model.md` `Spool.finished`, `Spool.empty`)
- [X] T012 [US2] Set `Spool.empty` on a run-out and handle `Spool.gone` in `app/printshop/spool_sync.py` (`data-model.md` `Spool.empty`, `Spool.gone`)
- [X] T013 [US2] Add the two routes to `actions_for` in `app/printshop/web.py` (`contracts/usage-api.md`)

### Page

- [X] T014 [US2] Show the owner a picture of the question, the finish and reopen buttons and a finished roll on the shelf (saved in `specs/006-filament-usage/mockups/finishing.js`), and get approval
- [X] T015 [US2] Add the "reads empty" rule to `web/src/filament/spools.ts`
- [X] T016 [US2] Ask about an empty roll in `web/src/filament/Filament.svelte` (Finished, or some left with a weight; never for guests), then say what's left or coming with "Buy again"
- [X] T017 [US2] Add finish and reopen and the finished date to `web/src/filament/SpoolCard.svelte`, and the date to `web/src/filament/Shelf.svelte`
- [X] T054 [US2] Draw the filament of the slot being printed from, off the roll and in a PTFE tube by one sweep off the nearer side of the desk, spoken for screen readers, in `web/src/printer/PrinterPanel.svelte`, `web/src/printer/Ams.svelte`, `web/src/printer/AmsLite.svelte` and `web/src/styles/` (spec FR-023), shown in T014's picture first
- [X] T018 [US2] Answer the two routes in `web/src/demo/server.ts` and add a roll at 0 g to `web/src/demo/data.ts`

**Checkpoint**: tried on the dev demo and approved. Usable by itself.

## Phase 4: User Story 1 - Filament chicken (P1)

**Goal**: a playful sign on a roll that's nearly gone, and a tally of gambles won.

**Independent test**: print from a made-up roll under the set weight, then from a full one.

### Tests

- [X] T019 [P] [US1] Test in `tests/test_settings.py`: `edge_g` is 30 unless set, takes 0, and refuses nonsense (`data-model.md` `Settings.edge_g`)
- [ ] T020 [P] [US1] Test in `tests/test_projects.py`: `Print.edge` is noted, a finish sets `wins` once, and a run-out, failure or stop sets none (`data-model.md` `Print.edge`, `Print.wins`)
- [ ] T021 [P] [US1] Test in `tests/test_maintenance.py`: a running task's `need` is read, is null when absent or odd, and a print start asks for at most one sync a minute (`research.md` 4)
- [X] T022 [P] [US1] Test in `tests/test_web.py`: guests get `edge_g`, and no tally in `/api/state`
- [X] T023 [P] [US1] Test in `web/src/filament/spools.test.ts`: which sign shows: subtle at or under `edge_g` on hand, superpower only at 0 g while `in_print`, neither when `edge_g` is 0, and when `need` makes more of the subtle one

### Server

- [X] T024 [US1] Add `edge_g` to `app/printshop/settings.py` and keep it in `guest_state` in `app/printshop/state.py` (`data-model.md` `Settings.edge_g`)
- [ ] T025 [US1] Note `Print.edge` and set `Print.wins` in `app/printshop/print_log.py` (`data-model.md` `Print.edge`, `Print.wins`)
- [ ] T026 [US1] Read the running task's need in `app/printshop/maintenance.py`, ask for a sync at a print start in `app/printshop/bambu.py`, and add `need` to each spool in `app/printshop/state.py`

### Page

- [X] T027 [US1] Show the owner pictures of the subtle sign (the shiver, and its still shake lines) and the superpower aura on the shelf, at the AMS slot and on the job, moving and still, and the win (saved in `specs/006-filament-usage/mockups/chicken.html`), and get approval
- [X] T028 [US1] Add the two-sign rule to `web/src/filament/spools.ts`, and `edge_g` and `need` to `web/src/types.ts`
- [X] T029 [US1] Draw both signs in `web/src/filament/Shelf.svelte`, `web/src/printer/Ams.svelte`, `web/src/printer/AmsLite.svelte` and `web/src/printer/PrinterPanel.svelte`, with styles in `web/src/styles/`, following `prefs`
- [ ] T030 [US1] Show the win once, briefly, in `web/src/printer/PrinterPanel.svelte`
- [X] T058 [US1] Make a low roll that isn't in the print shy of the mouse, on the shelf only, in `web/src/filament/Shelf.svelte`; nothing on touch screens or with motion reduced; test the fear curve in `web/src/filament/spools.test.ts`
- [X] T031 [US1] Add the "on the edge (g)" setting to `web/src/shell/Settings.svelte`
- [X] T032 [US1] Add a nearly empty roll and a 0 g roll, each feeding a made-up print, to `web/src/demo/data.ts` and `web/src/demo/server.ts`

**Checkpoint**: tried on the dev demo and approved.

## Phase 5: User Story 3 - See how much filament gets used (P2)

**Goal**: a usage section on the Filament tab.

**Independent test**: compare each figure with a hand count of the made-up prints.

### Tests

- [ ] T033 [P] [US3] Test in `tests/test_maintenance.py`: `split` is read, and is empty when missing or not adding up (`data-model.md` `AccountPrint.split`)
- [ ] T034 [P] [US3] Test in `tests/test_usage.py`: the credit order, each print once, failed prints (`research.md` 6), hand entries, deleted rolls, costs with unpriced grams, and totals within 1% of the sources (`data-model.md` `UseLine`, `HandEntry`)
- [ ] T035 [P] [US3] Test in `tests/test_web.py`: `/api/usage` for a guest has no costs or secret names, and is refused with `hide_usage` (`contracts/usage-api.md`)
- [ ] T036 [P] [US3] Test in `web/src/filament/usage.test.ts`: totals by month, material, color and project, most used first, with Unknown

### Server

- [ ] T037 [US3] Read `split` in `parse_task` in `app/printshop/maintenance.py`, log the field names (never values) seen once, and use the failed-print figure in the Equipment total (`research.md` 1, 6)
- [ ] T038 [P] [US3] Append hand entries in `use` in `app/printshop/library.py` (`data-model.md` `HandEntry`)
- [ ] T039 [P] [US3] Add `hide_usage` to `app/printshop/settings.py` (`data-model.md` `Settings.hide_usage`)
- [ ] T040 [US3] Make `app/printshop/usage.py`: use lines and wins from account history, print log and hand entries, with projects matched as in `app/printshop/project_view.py` (`data-model.md` `UseLine`)
- [ ] T041 [US3] Serve `GET /api/usage` in `app/printshop/web.py`, filtered for guests through `app/printshop/projects.py` (`contracts/usage-api.md`)

### Page

- [ ] T042 [US3] Show the owner a picture of the section, wide, narrow and folded, and as a guest (saved in `specs/006-filament-usage/mockups/usage.html`), and get approval (read the dataviz skill first)
- [ ] T043 [US3] Put the sums in `web/src/filament/usage.ts` and the types in `web/src/types.ts`
- [ ] T044 [US3] Make `web/src/filament/Usage.svelte` (bars drawn with CSS, empty state, "since" date) and add it to `web/src/filament/Filament.svelte`, with the tally of wins
- [ ] T045 [US3] Add "hide usage from guests" to `web/src/shell/Settings.svelte`
- [ ] T046 [US3] Answer `/api/usage` in `web/src/demo/server.ts` with made-up lines in `web/src/demo/data.ts`

**Checkpoint**: tried on the dev demo and approved.

## Phase 6: User Story 4 - Look back at a roll (P3)

**Goal**: a roll shows what it was printed into. Needs Phase 5.

**Independent test**: finish a made-up roll with prints and open it from Finished.

- [ ] T047 [US4] Test in `web/src/filament/usage.test.ts`: one roll's prints, its wins, and the grams not recorded
- [ ] T048 [US4] Show the owner a picture of the roll's history on its card (saved in `specs/006-filament-usage/mockups/roll-history.html`), and get approval
- [ ] T049 [US4] Add the history to `web/src/filament/SpoolCard.svelte` using `web/src/filament/usage.ts`, hidden from guests when the stats are

## Phase 7: Polish

- [ ] T050 [P] Describe the feature, the new fields and the unverified details in `PRINTSHOP.md`, and mark Filament Chicken as built in `IDEAS.md`
- [ ] T051 [P] Mention finishing, filament chicken and usage in `README.md`
- [ ] T052 Go through `quickstart.md` on the dev demo, including reduce motion, no animations and both folded layouts
- [ ] T053 After the first real run-out and sync, compare `research.md` 1 to 4 with what was seen, by looking only, and record it there

## Dependencies

- Phase 1, then Phase 2, then the stories.
- US2 and US1 need only Phase 2. US1's `spools.ts` and `Shelf.svelte` tasks follow US2's.
- US5 needs Phase 2. Its low and 0 g scenarios show their animations once US1 is built.
- US3 needs Phase 2; its tally needs US1. US4 needs US3.
- T053 waits for real hardware and doesn't block a release.

## Parallel opportunities

The `[P]` tests in each phase touch different files and can be written together: T002-T003, T007-T010, T019-T023,
T033-T036. T038-T039 and T050-T051 too. Within a story, the server can be built while the picture awaits approval.

## Implementation strategy

1. **MVP**: Phases 1 to 3. An empty roll is handled properly, which is what's needed now.
2. Add filament chicken (Phase 4) and try it.
3. Add usage (Phase 5), then looking back (Phase 6). Each lands on `dev` only once approved.
