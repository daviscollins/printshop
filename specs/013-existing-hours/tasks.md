---
description: "Tasks for the hours already on the printer"
---

# Tasks: Hours Already on the Printer

**Input**: the documents in `specs/013-existing-hours/`

**Tests**: included, because the constitution requires them for a change in server or page logic. Within a story they come first,
and are seen to fail.

**Where to work**: a worktree of its own (`.claude/worktrees/hours`, local branch `existing-hours`, never pushed), because
`012-in-app-updates` was being built in the usual one. Each story is tried on the dev demo (`./dev-site.sh`)
with before and after pictures. Nothing lands on `dev` until the owner approves.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: different files and no unfinished dependency, so it can be done alongside others
- **[Story]**: the user story in [spec.md](./spec.md)

## Phase 1: Setup

- [X] T001 Check that `012-in-app-updates` isn't being worked on in the worktree at the moment, that its changes there (`update.sh`, `setup.sh`, `compose.yaml` and others) are landed or left alone, and that `next` is level with `dev`. Leave the uncommitted change to `specs/006-filament-usage/research.md` alone, and bring `specs/013-existing-hours/` into the worktree
- [X] T002 Record a passing start: the server's tests, and `npm run check` and `npm test` in `web/`, as `specs/013-existing-hours/quickstart.md` (Setup) says
- [X] T003 Take the "before" pictures that `specs/013-existing-hours/quickstart.md` (Setup) lists, and note every number on the demo's Equipment tab (SC-005). Keep them outside the repository

## Phase 2: Foundational

**Goal**: printshop can keep a reading and knows whose it is. Nothing uses it yet.

- [X] T004 Test in `tests/test_maintenance.py`: every line of the contract's table of typed numbers (`contracts/http-api.md`), each line of the table under "Whose it is" in `data-model.md`, replacing, clearing, two entries for one serial number, a damaged list or entry, and that other fields of `care.json` stay
- [X] T005 Write `parse_hours()` in `app/printshop/maintenance.py` by the contract's table, within the limits of `Reading.hours` in `data-model.md`
- [X] T006 Write `reading()`, `set_reading()` and `claim_reading()` in `Maintenance` in `app/printshop/maintenance.py`, on the list `readings` in `care.json`: matching by `Reading.serial`, `Reading.printer` and `Reading.model`, and setting `Reading.at`, all as `data-model.md` (Reading) defines them. `reading()` writes nothing

## Phase 3: User Story 1 - Enter the printer's hours (P1)

**Goal**: type the total in Settings, and the meter shows it and goes on from there.

**Independent test**: with 5.6 known hours, enter 968 in Settings and see 968.0. After a 2-hour print, see 970.0.

- [X] T007 [US1] Test the counting in `tests/test_maintenance.py`: `hours` and `known` with and without a reading, 968 and then 2 more hours, and that `month`, `daily`, `prints`, `good`, `kg`, `meters`, `longest` and `since` are the same with a reading (FR-008, FR-010, FR-011)
- [X] T008 [US1] Test the route in `tests/test_web.py` and `tests/test_printers.py`: each answer in `contracts/http-api.md`, a body without `hours`, a guest refused, one printer's reading leaving the other's total alone, several printers and none named, and that guests get neither `known` nor the reading's `hours`, and nobody a serial number
- [X] T009 [US1] Give `Usage` in `app/printshop/maintenance.py` the reading: `known`, and `hours` by the table under "Hours printed" in `data-model.md`. `Maintenance.view()` finds the reading and sends it as the contract says
- [X] T010 [US1] In `care_view` in `app/printshop/printer.py`, pass the printer's serial number, or else its `known` one, for finding the reading only. Which prints count for which printer doesn't change
- [X] T011 [US1] Add `/api/setup/printer/hours` to `app/printshop/web.py`, comparing with the `known` of the view that the state is made of, and take the owner's fields out in `guest_state` in `app/printshop/state.py`
- [X] T012 [US1] In `app/server.py`, call `claim_reading()` when a printer is saved, so a reading entered before connecting gets its `Reading.serial` (`data-model.md`, Changes). Test it in `tests/test_setup.py`, with a corrected model, a replaced printer, and one deleted and added again
- [X] T013 [P] [US1] Add `known` and `reading` to `Care` in `web/src/types.ts`, and `hours` to every model's `help` in `web/src/lib/models.ts`, from the table in `research.md` (Where each model shows it). Test in `web/src/lib/models.test.ts` that each offered model has one
- [X] T014 [US1] Answer the route in `web/src/demo/server.ts` as the contract says, with a reading for each place that a deleted printer gets back, and made-up numbers in `web/src/demo/data.ts`. Test it in `web/src/demo/server.test.ts`
- [X] T015 [US1] Let `confirm` in `web/src/lib/dialog.svelte.ts` take a word for "no", staying "Keep it" without one, and write `web/src/setup/hours.ts`: it sends the number, and asks "Go back" or "Use 10" when it's below what's known
- [X] T016 [US1] Add the row "Hours on its screen" under each printer in `web/src/shell/Settings.svelte`: a text field with a decimal keyboard and the class `amount`, a name for screen readers that includes the printer's, and small text with only where to look. A refused number puts back what was there
- [X] T017 [US1] In `web/src/equipment/Maintenance.svelte`, say "Read from its screen *date*" when there's a reading. Check the meter at 100000.0, and make it fit in `web/src/styles/maintenance.css` if it doesn't
- [X] T018 [US1] Go through quickstart.md, part 1, and the measuring in part 5, and show before and after pictures. Settle the row in Settings with two printers and the line under the meter with the owner

## Phase 4: User Story 2 - Older prints are never counted twice (P1)

**Goal**: whatever arrives later, the total stays right.

**Independent test**: enter 968, then import 300 older hours and 4 newer ones. The total is 972.

- [X] T019 [US2] Test in `tests/test_maintenance.py`: older prints imported after a reading, a newer print that's in both the log and the account, a newer one that arrives late, one that was running at the reading, and an account's print that spans it (FR-009, SC-003). Fix `Usage` in `app/printshop/maintenance.py` if one fails; the design expects none to

## Phase 5: User Story 3 - Asked during setup (P2)

**Goal**: adding a printer ends with one optional question, beside what printshop already found.

**Independent test**: on the demo's fresh start, add a printer with and without signing in, then a second one. Skip once and save once.

- [X] T020 [US3] Test `reading` in the account's view, in `tests/test_maintenance.py` or a new `tests/test_bambu.py`: true from `sync_soon()`, false after the history was read, after it failed, after the spools failed, and with nobody signed in. For guests it's false (`tests/test_web.py`)
- [X] T021 [US3] Write it in `app/printshop/bambu.py`, and send `false` to guests from `app/printshop/state.py`
- [X] T022 [P] [US3] Add `reading` to `Cloud` in `web/src/types.ts`, and play it out for a moment after signing in, in `web/src/demo/server.ts`
- [X] T023 [US3] Test in `web/src/setup/setup.test.ts` when the step is asked (a printer was added and has no reading) and what it says: prints still being read, some found, none
- [X] T024 [US3] Put both in `web/src/setup/asking.ts`, and add the step to `web/src/setup/Wizard.svelte`: "Has it printed before?", one field, "Skip" and "Save", with the model's `help.hours`. `afterPrinter` and the end of the account step lead there, a number that's still arriving fills in by itself, and a typed one is never overwritten
- [X] T025 [US3] Go through quickstart.md, part 3, with the keyboard and at 375 wide too, and show pictures. Settle the step's words with the owner

## Phase 6: User Story 4 - Upkeep that goes by total hours (P3)

**Goal**: a filter that has run 1,300 hours isn't shown as new.

**Independent test**: on the demo's H3C, enter 1300: 140 hours left. Mark the filter as done: 1440 left.

- [X] T026 [US4] Test in `tests/test_maintenance.py` each line of the table under "Upkeep by hours" in `data-model.md`, undoing a mark, and that no job by days, prints or the axes' table changes with a reading (FR-012)
- [X] T027 [US4] Count it in `view_task` in `app/printshop/maintenance.py`, with `all` as in the contract, also in `CareTask` in `web/src/types.ts`
- [X] T028 [P] [US4] Do the same for the filter in `web/src/demo/server.ts`, with a test in `web/src/demo/server.test.ts`
- [X] T029 [US4] Say "Not logged yet" and "In total" with the hours in `web/src/equipment/CareCard.svelte` when `all` is set
- [X] T030 [US4] Go through quickstart.md, part 4, and show before and after pictures

## Phase 7: Polish

- [X] T031 [P] Update `PRINTSHOP.md`, "Printer hours and maintenance": what a reading is, whose it is, what doesn't look at it, and `cloud.reading`
- [X] T032 [P] Add a line about it to the setup section of `README.md`
- [X] T033 Go through the edge cases in `specs/013-existing-hours/spec.md`, and compare the Equipment tab without a reading with T003's numbers (SC-005)
- [X] T034 Run every check once more, then `./dev-site.sh`. The owner tries it on the dev demo and approves
- [X] T035 Before the commit, check what's staged for anything private, such as a serial number in a test
- [ ] T036 After a release has it, ask the owner whether to post on issue 2, asking julz24 if their total is right (SC-007). Nothing is posted without a yes

## Dependencies

- Phases 1 and 2 come first. Phase 7 needs every story that's going out.
- User Story 2 needs only User Story 1's counting (T009). It's a test of it, so it goes out with it.
- User Story 3 needs User Story 1's route, `hours.ts` and demo (T011, T013 to T015).
- User Story 4 needs only T009 and the demo's reading (T014).

**Parallel**, once what it needs is there: T013 beside T009 to T012. T019 beside T013 to T017. T022 beside T020 and T021. T028 beside
T026 and T027. T031 beside T032. Changes to `maintenance.py`, `tests/test_maintenance.py` and `demo/server.ts` go one at a time.

**Smallest useful version**: User Stories 1 and 2, which settle the issue. T031 to T035 are then done for those.

**Order**: by phase, with pictures at the end of each story that has something to see.
