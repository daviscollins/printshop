---
description: "Tasks for several printers, a desk for each"
---

# Tasks: Several Printers, a Desk for Each

**Input**: the documents in `specs/009-multiple-printers/`

**Tests**: included, because the constitution requires them for any change in server or page logic. Write each
phase's tests first and see them fail. Made-up reports, serial numbers and addresses only.

**Where to work**: the dev worktree (`.claude/worktrees/dev`), on `next`. What the owner can see or click is shown
before and after on the dev demo (`./dev-site.sh`) and approved before it lands on `dev`.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: different files and no unfinished dependency, so it can be done alongside others
- **[Story]**: the user story in [spec.md](./spec.md)

User Story 2 comes before User Story 1. Both are P1, and with the syncing done first no version can mix up two
printers' weights.

## Phase 1: Setup

- [X] T001 Run the Python tests, and `npm run check` and `npm test` in `web/`, as in `specs/009-multiple-printers/quickstart.md`, to record a passing start
- [X] T002 Add to `tests/support.py`: a `data/` folder as the last release leaves it (every file, with a hand-picked slot, a fitted plate and hotend, a finished spool and a running print), a second and third made-up printer, and a helper that sends two printers' reports in turn

## Phase 2: Foundational (blocks every story)

**Goal**: everything has room for several printers, and there is still one. Nothing looks different.

### Tests

- [X] T003 [P] Test in new `tests/test_printers.py`: a `printer.json` from before is one printer with id `first`; writing it back keeps every field; one with `more`, read by today's rules, is the first printer intact
- [X] T004 [P] Test in `tests/test_printers.py` with a stand-in connection: a follower starts for each connected printer; saving or refusing one leaves the other's connection open; a removed one stops; a new fingerprint is saved to the right printer
- [X] T005 [P] Test in `tests/test_web.py` which printer a request is for: the only one when it isn't named, refused when there are several or the id is unknown (`contracts/http-api.md` "Which printer")
- [X] T006 [P] Test in new `web/src/lib/desks.test.ts` that a state with one printer gives the page the `model`, `printer`, `care` and `found` it reads today, that the desk last used is picked, and that the first is picked if it's gone

### Work

- [X] T007 Write `app/printshop/printers.py`: the list in `printer.json`, `get`, `only` and `save` for one printer, and a follower for each (`research.md` 1 to 3; `data-model.md` `Printer.id`, `Printer.name`, `Printer.serial`, `Printer.more`, `Printer.removed`)
- [X] T008 Have `Printer` in `app/printshop/printer.py` take its id and its own settings, reconnect only when those change, and save its fingerprint through `printers.py`
- [X] T009 Move `Setup` in `app/printshop/setup_wizard.py` onto `printers.py` for one printer, `migrate`, `found` and `seed` included, and wire it up in `app/server.py`
- [X] T010 Send `printers` in `/api/state` from `app/printshop/state.py`, for owner and guests, and `last` from the print log (`contracts/http-api.md`)
- [X] T011 Give `/api/projects` its own smaller call for which spools are loaded, in `app/printshop/state.py` and `app/printshop/web.py`, in place of the whole state
- [X] T012 Settle which printer a request is for in one place in `app/printshop/web.py`, and pass it to the slot, restore, care, part and setup actions
- [X] T013 Describe `printers` in `web/src/types.ts`, and have `web/src/lib/desks.ts` and `web/src/store.svelte.ts` put the desk's where the page reads it now. Remember `deskAt` through `storage`
- [X] T014 Send the new state from the demo in `web/src/demo/server.ts` and `web/src/demo/data.ts`, still with one printer
- [X] T015 Check on the dev demo that every tab looks as before, on a computer and a phone (FR-026, SC-006)

**Checkpoint**: all tests pass and nothing looks different.

## Phase 3: User Story 2 - One filament library for all printers (P1)

**Goal**: two printers can report at once without touching each other's spools, slots or prints. No one can add a
second yet.

**Independent Test**: in the tests, two printers print at once, each from its own slot `0-1`. Each spool loses only
what its print used, and one moved between them is in one place.

### Tests

- [X] T016 [P] [US2] Test in `tests/test_spool_sync.py`: slot `0-1` picked by hand on one printer leaves the other's alone; a finished spool in one is neither marked gone nor reopened by the other's reports; one that moved to another printer with filament on it is reopened
- [X] T017 [P] [US2] Test in `tests/test_spool_sync.py`: with several printers `mount` only counts for a device that is one of them, and with one it counts as today
- [X] T018 [P] [US2] Test in `tests/test_printers.py` a spool moved while the first printer is off: it's in the second only, also after the first's old report is repeated, and its weight is kept
- [X] T019 [P] [US2] Test in `tests/test_projects.py` two prints at once, reported in turn: neither ends the other, each notes its own spools, a slot emptied on one doesn't count as run out on the other, and a print from before with no `printer` ends as it should
- [X] T020 [P] [US2] Test in `tests/test_usage.py` two prints of one name started a minute apart on two printers: each joins its own entry of the history

### Work

- [X] T021 [US2] Key `slots` and `slot_tray` by printer through one helper in `app/printshop/library.py`, and use it in `app/printshop/spool_sync.py`, `app/printshop/state.py` and `assign_slot` (`data-model.md` "Spool")
- [X] T022 [US2] Record `Spool.seen_in` in `app/printshop/spool_sync.py` and let only that printer's report mark a spool gone. Add it to `BOOKKEEPING` in `app/printshop/state.py` (`data-model.md` `Spool.seen_in`)
- [X] T023 [US2] Note in `app/printshop/printer.py` when a tag appeared in a slot, and give a spool two printers claim to the later one in `fill_slots` in `app/printshop/state.py`. Send `loaded` and `loaded_in` (`research.md` 4)
- [X] T024 [US2] Limit `mount` in `find_loaded` and `slot_of` when there are several printers, and log once what Bambu calls an entry's fields, never what's in them, in `app/printshop/spool_sync.py` (`research.md` 5)
- [X] T025 [US2] Record `Print.printer` and find the running print by printer in `track`, `in_print` and `change_model` in `app/printshop/print_log.py` (`data-model.md` `Print.printer`)
- [X] T026 [US2] Keep prints of different printers apart when joining by start time in `app/printshop/usage.py`
- [X] T027 [US2] Name the printer on a loaded spool when there are several, in `web/src/filament/SpoolCard.svelte`, `web/src/filament/SlotCard.svelte` and `web/src/filament/spools.ts` (`contracts/desk.md` "Words"), and send `printer` with the slot requests

**Checkpoint**: two printers' reports can't mix. With one printer, nothing has changed.

## Phase 4: User Story 1 - Add another printer and move between desks (P1) 🎯 MVP

**Goal**: a second printer is added in the wizard and the owner moves between two desks. In an installation, "Add
printer" stays off until T062. In the demo it's on.

**Independent Test**: on the dev demo, add an A1 mini and switch from each tab. The top desk and the Equipment tab
change together, and the other printer's progress is in the tray.

### Tests

- [X] T028 [P] [US1] Test in `tests/test_setup.py`: `"new"` adds a printer and leaves the first alone; a serial that's already set up is refused by name; another model than picked is saved for the new one only; trying again after a failed connection doesn't add a third; a second P2S is "P2S 2"
- [X] T029 [P] [US1] Test in `tests/test_web.py`, by searching a guest's state as text with three printers: no serial, address, code, `found`, `seen_in`, cost or secret print name. A guest can't add a printer
- [X] T030 [P] [US1] Test in `web/src/lib/desks.test.ts` every state in the tray (`research.md` 11), with 12 hours after a print as the limit, and the full words for screen readers
- [X] T031 [P] [US1] Test in `web/src/lib/desks.test.ts` which running print a desk shows with two printing, and what the browser tab says

### Work

- [X] T032 [US1] Let `set_printer` in `app/printshop/setup_wizard.py` add a printer or change a given one, and send all of them from `GET /api/setup`, with whether one can be added (`contracts/http-api.md`; `data-model.md` `Printer.serial`, `Printer.name`). Add the switch that keeps adding off to `app/printshop/printers.py`
- [X] T033 [US1] Add and change printers in `web/src/setup/Wizard.svelte` and `web/src/setup/open.ts`, asking for Bambu's account only if nobody is signed in (`contracts/desk.md` "The wizard")
- [X] T034 [US1] List the printers with "Change" and "Add printer" in `web/src/shell/Settings.svelte`, with Bambu's account on a row of its own
- [X] T035 [US1] Build `web/src/shell/DeskTray.svelte` and its styles in `web/src/styles/desk.css` and `web/src/styles/minimal.css` from "Tray" in `specs/009-multiple-printers/mockups/desks.js`, and place it under the header in `web/src/App.svelte`. Only with two or more printers (`contracts/desk.md`)
- [X] T036 [US1] Slide the printer's things at the top and the desk on the Equipment tab together, in `web/src/App.svelte` and `web/src/equipment/Setup.svelte`, by `prefs`. A press during a slide goes to the last one pressed. No slide between a standard and a minimal desk
- [X] T037 [US1] Take the desk's printer's print in `printing` and `livePrint` in `web/src/projects/projects.ts`, and set the browser tab from all desks in `web/src/App.svelte`
- [X] T038 [US1] Keep an open card with the printer it was opened for, in `web/src/filament/SlotCard.svelte`, `web/src/equipment/CareCard.svelte`, `web/src/equipment/PartEditor.svelte` and `web/src/equipment/AddPart.svelte`
- [X] T039 [US1] Play several printers in the demo: adding one, with its own print and spools, in `web/src/demo/setup.ts` and `web/src/demo/server.ts`, with tests in `web/src/demo/setup.test.ts`, and a scene with two in `web/src/demo/scenarios.ts`
- [X] T040 [US1] Lay the tray out for the folded screens in `web/src/styles/fold.css`, and for more than four printers on a phone. Measure its left edge against the wordmark and the AMS
- [X] T041 [US1] Show the owner the tray, the switching and the wizard on the dev demo, on both desks, a computer and a phone, and get approval

**Checkpoint**: two desks, both followed, and both parts of the page always about the same printer.

## Phase 5: User Story 3 - Accessories on every board they fit (P2)

**Goal**: each board has what fits its printer, and shared items are one item with one count.

**Independent Test**: with a P2S and an A1, a part for both and one for the A1 only: read both boards, use one up at
one desk, and check the other.

### Tests

- [X] T042 [P] [US3] Test in `tests/test_library.py`: `on` without `in_use` is the first printer's; one plate moves between printers, two can be on both; no edit, use, deletion, change of model or newly plugged-in AMS puts more in use than there are; changing one printer leaves the other's plate, hotend and AMS units
- [X] T043 [P] [US3] Test in `tests/test_tool_items.py` two P3Cs: positions, hours and serial numbers stay with their own
- [X] T044 [P] [US3] Test in new `web/src/equipment/fits.test.ts`, for every pair of models, that each of Bambu's products is on the boards it's sold for and no others (SC-005), that an unknown one is on every board, that the owner's choice wins, and that one fitting none set up is on all, labeled
- [X] T045 [P] [US3] Test in `tests/test_orders.py` that a line for any of the printers set up is accepted without a warning, and gets that printer's fit

### Work

- [X] T046 [US3] Add `Accessory.in_use` to `app/printshop/accessories.py` and make its rules about one printer: `edit`, `use`, `fit_to_printer`, `take_off_others`, `fit_hotends`, `swap_printer` and what it calls, `pick_ams`, `connected`, `set_up` and the starter kit (`data-model.md` `Accessory.on`, `Accessory.in_use`, `Accessory.was_on`). The present tests pass unchanged first
- [X] T047 [US3] Find a rack's tools by printer in `app/printshop/tool_items.py`, with `tools_seen` and hours for each (`data-model.md` `Accessory.position`)
- [X] T048 [US3] Accept and check `for_models`, count it in `identity`, and count only spares that fit in `spares_for`, in `app/printshop/accessories.py` and `app/printshop/maintenance.py` (`data-model.md` `Accessory.for_models`)
- [X] T049 [US3] Go by all printers when matching an order in `app/printshop/order_import.py`, and in `web/src/orders/OrderReview.svelte`
- [X] T050 [US3] Write `web/src/equipment/fits.ts` in the order of `research.md` 9, using the products in `web/src/equipment/bambu.ts`
- [X] T051 [US3] Give each desk its own `on` and count from `in_use` in `web/src/lib/desks.ts`, and use them in `web/src/equipment/parts.ts` and `web/src/equipment/setup.ts`
- [X] T052 [US3] Show on `web/src/equipment/Equipment.svelte` only what fits, "On the A1 mini" for what's in use elsewhere, and "For …" for what fits none
- [X] T053 [US3] Let the owner pick the models an accessory is for in `web/src/equipment/PartEditor.svelte`, and send `printer` with what it saves
- [X] T054 [US3] Offer what fits the desk in front in `web/src/equipment/AddPart.svelte`, and open the wizard there in place of "One printer for now"
- [X] T055 [US3] Play all of it in `web/src/demo/server.ts` and `web/src/demo/setup.ts`, then show the owner both boards and the editor, before and after, and get approval

**Checkpoint**: every board is right for its printer, and no count is wrong.

## Phase 6: User Story 4 - Upkeep for each printer (P2)

**Goal**: each printer has its own list, records and hours.

**Independent Test**: with two P2S, mark a job done on one and check the other's list.

- [X] T056 [P] [US4] Test in `tests/test_maintenance.py`: a `care.json` from before is the first printer's; two of a model keep apart what's done, their hours and their counters; an unconnected one doesn't count prints of a serial that's another printer's; a change of model on one leaves the other's list
- [X] T057 [US4] Keep a book for each printer in `app/printshop/maintenance.py`, with the history shared (`data-model.md` "Upkeep"; `research.md` 6 and 7)
- [X] T058 [US4] Send each printer's care in `app/printshop/state.py`, and `printer` with "I did this" in `web/src/equipment/CareCard.svelte`
- [X] T059 [US4] Give each printer its own jobs and hours in `web/src/demo/data.ts` and `web/src/demo/server.ts`, and check on the dev demo that the Equipment tab's hours and list change with the desk

**Checkpoint**: nothing is shared that shouldn't be. Two printers can safely be set up.

## Phase 7: User Story 5 - Change or remove a printer (P3)

**Goal**: rename, reconnect and remove, with nothing lost. Then adding printers is turned on.

**Independent Test**: add a printer, print with it, remove it, check spools, history and accessories, and add it back.

- [X] T060 [P] [US5] Test in `tests/test_printers.py` and `tests/test_web.py`: names that are empty, too long or taken are refused; removing keeps spools, prints, accessories and upkeep and forgets the code; adding it back by serial returns its id, upkeep and what was on it; removing the first leaves the second whole; a guest can do neither
- [X] T061 [US5] Rename and remove in `app/printshop/printers.py`, `app/printshop/accessories.py` and `app/printshop/web.py` (`contracts/http-api.md`; `data-model.md` `Printer.name`, `Printer.removed`, `Accessory.was_with`)
- [X] T062 [US5] Turn on adding printers: take the switch out of `app/printshop/printers.py`, `app/printshop/setup_wizard.py` and `web/src/shell/Settings.svelte`
- [X] T063 [US5] Add the name to `web/src/setup/Wizard.svelte`, bring the first desk in front when the one shown is removed, put a Delete button beside each printer's Change in `web/src/shell/Settings.svelte`, asking first, and do the same in `web/src/demo/server.ts`
- [X] T064 [US5] Show the owner renaming, removing and adding back on the dev demo, and get approval

**Checkpoint**: the feature is whole.

## Phase 8: User Story 6 - Try it in the demo (P3)

**Goal**: a visitor can try all of it.

**Independent Test**: in the demo, add printers of the same and of other models, and go through stories 1 to 5.

- [X] T065 [US6] Test in `web/src/demo/setup.test.ts` two of one model, an H3C beside a P2S, and four printers, and that the filled demo is as it was after a reload
- [X] T066 [US6] Fill the gaps this finds in `web/src/demo/setup.ts`, `web/src/demo/server.ts` and `web/src/demo/rack.ts`
- [X] T067 [US6] Go through `specs/009-multiple-printers/quickstart.md` "On the dev demo", all 15 steps, and fix what's found

## Phase 9: Polish

- [X] T068 [P] Say in `README.md` that several printers work, each with its desk, and that two real ones haven't been tried (FR-029)
- [X] T069 [P] Describe `printers.py`, the new fields, whose data is whose, and the tray in `PRINTSHOP.md` and `ARCHITECTURE.md`
- [X] T070 Search `app/printshop/` and `web/src/` for places that still take there to be one printer, and for `prints[-1]`
- [X] T071 Time the first drawing and a switch with four printers against one, on a computer and a phone (SC-008)
- [X] T072 Run a copy of the data through `./preview.sh`, then compare the files before and after: only added fields, nothing lost
- [X] T073 Run every check in `specs/009-multiple-printers/quickstart.md`, look through what is staged for anything private, and land on `dev` once the owner has approved
- [ ] T074 When the owner chooses to release, write notes that ask people with two printers what they see, and say what's needed for untagged spools (`research.md` 5)

## Dependencies

- Phase 2 before everything. T002 before the tests that use its data.
- T007 before T008 to T012. T010 before T013, and T013 before T014.
- US2 before US1: nobody may add a printer before the syncing is safe.
- US1 before US3, US4 and US5 on the page. Their server parts need only Phase 2.
- T046 before T047 and T051. T050 and T051 before T052.
- T062 only after US2, US1, US3 and US4 are done.
- US6 last, though each story's part of the demo is built with it.

## Parallel opportunities

"[P]" tests in one file are independent of each other, but are written by one person at a time.

- Phase 2: T003 to T006.
- US2: T016 to T020. Then T025 and T026 beside T021 to T024.
- US1: T028 to T031. Then T032 beside T035.
- US3: T042 to T045. Then the server (T046 to T048) beside T050.
- US4's server part (T056, T057) beside US3's page part (T050 to T054).
- Polish: T068 and T069.

## Implementation strategy

1. **Phase 2 and US2** can land by themselves. Nothing new shows.
2. **MVP: US1**, on the dev demo. The owner sees and approves the switching before the rest follows its look.
3. **US3 and US4**, then **US5**, which turns adding on (T062).
4. **US6** and polish, then a release when the owner wants one.
