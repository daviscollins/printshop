---
description: "Tasks for Bambu Lab H3C and P3C support"
---

# Tasks: Bambu Lab H3C and P3C Support

**Input**: the documents in `specs/008-h3c-p3c-support/`

**Tests**: included, because the constitution requires them for any change in server or page
logic. Write each phase's tests first and see them fail. Made-up reports only, written by hand in the
shapes in `research.md` and `printer-notes.md`, with invented serial numbers.

**Where to work**: the dev worktree (`.claude/worktrees/dev`), on `next`. What the owner can see or
click is shown before and after on the dev demo (`./dev-site.sh`) and approved before it lands on
`dev`. To look at a printer that isn't offered yet, set `offered` true in the worktree and don't
commit that.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: different files and no unfinished dependency, so it can be done alongside others
- **[Story]**: the user story in [spec.md](./spec.md)

## Phase 1: Setup

- [X] T001 Run the Python tests, and `npm run check` and `npm test` in `web/`, as in `specs/008-h3c-p3c-support/quickstart.md`, to record a passing start
- [X] T002 Add made-up reports to `tests/support.py`: an idle and a printing H3C and P3C, a tool change as a series of reports, outside filament on tools 1 and 8, and an external AMS (`research.md`)

## Phase 2: Foundational (blocks every story)

**Goal**: a model can have a rack and an AMS of its own, and a job can come due by hours or by a
warning. The five printers look and behave as before.

- [X] T003 [P] Test in `tests/test_models.py` that `models.py` and `models.ts` agree on `tools` and `own_ams`, and that the five existing models have 0 and ""
- [X] T004 [P] Test in `tests/test_maintenance.py`: a job with `hours` at 1439 and 1440, a job with `codes` and no interval (`left` null until its warning, `says` true with it, cleared by "I did this"), a warning that is seventh in the report, and the P2S's Z screws job as before
- [X] T005 Add `tools` and `own_ams` to every model in `app/printshop/models.py` and `web/src/lib/models.ts` (`data-model.md` `Model.tools`, `Model.own_ams`)
- [X] T006 In `app/printshop/maintenance.py`, let jobs have `hours`, `codes` and `needs`, move `GREASE_Z` to the `codes` of every `z` job in `app/printshop/models.py` that has it now, and pass upkeep every warning while the page still gets six (`contracts/printer-state.md` `care.tasks[]`)
- [X] T007 Show `left` null as "when the printer asks" and `unit` "hours" in `web/src/types.ts`, `web/src/equipment/care.ts`, `web/src/equipment/CareCard.svelte` and `web/src/equipment/Maintenance.svelte`, with a test in `web/src/equipment/equipment.test.ts`

**Checkpoint**: tests pass, nothing looks different.

## Phase 3: User Story 1 - Connect an H3C or P3C and track it (P1) 🎯 MVP

**Goal**: both can be tracked: every slot, the running print and filament used. Neither is offered in
setup yet.

**Independent Test**: the made-up reports in `tests/test_printer.py`, with `model` `H3C`, then `P3C`,
saved: 9 and 7 slots, and a four-tool print credited to the right four spools.

### Tests

- [X] T008 [P] [US1] Test in `tests/test_models.py` and `tests/test_setup.py`: `32X` is an H3C and `331` a P3C, another pick is corrected, neither takes an AMS lite, and neither needs an AMS
- [X] T009 [P] [US1] Test in `tests/test_printer.py`: all 9 and 7 slots in order, by units 32 and 33 and by another number with the right type; occupied slots from bits 28 and 37; two zones, one and none; `dry_time` with nothing drying shows nothing
- [X] T010 [P] [US1] Test in `tests/test_printer.py` which slot is marked: each built-in slot, none for outside filament on tools 1 and 8, and the tool change report by report, with no spool credited early
- [X] T011 [P] [US1] Test in `tests/test_spool_sync.py`: tagged spools in built-in slots lose what they gave, and an untagged slot can be set by hand, also when a removed spool still reads as loaded
- [X] T012 [P] [US1] Test in `tests/test_setup.py` an installation saved as a P2S with a `32X` serial: `found` is sent to the owner and never to guests, nothing switches by itself, and switching keeps connection, spools and printed hours. With history from a real P2S, that P2S's prints stay its own

### Work

- [X] T013 [US1] Add both to `app/printshop/models.py`, `offered` false, with empty job lists for now (`data-model.md` `Model.serial`, `Model.offered`, `Model.nozzles`, `Model.readings`, `Model.report_every`, `Model.partial`, `Model.ams`, `Model.hotends`, `Model.bed`, `Model.family`, `Model.tools`, `Model.own_ams`)
- [X] T014 [US1] Add both to `web/src/lib/models.ts` and `ModelId` in `web/src/types.ts`, beta, with the P2S's connection wording (`data-model.md` `Model.serial`, `Model.offered`, `Model.ams`, `Model.hotends`, `Model.bed`)
- [X] T015 [US1] In `app/printshop/printer.py`, name AMS types 6 and 7, and read built-in slots in `is_occupied` from the unit's type, not its number (`research.md` "Which slots hold a spool")
- [X] T016 [US1] In `feeding` in `app/printshop/printer.py`, for a model with `tools`, mark a slot only when `tray_now` and `snow` agree and no tool change is under way. Never units 247 to 255 (`research.md` "Which slot is being printed from")
- [X] T017 [US1] Send `built_in` and `zones`, built-in unit first, from `view_units` and `view_unit` in `app/printshop/printer.py`, with drying read from the zone's `info` (`contracts/printer-state.md` `printer.units[]`)
- [X] T018 [US1] Leave the built-in AMS out of what `Printer.models` in `app/printshop/printer.py` gives `Accessories.connected`, so it never becomes an accessory (`data-model.md` "Built-in AMS")
- [X] T019 [US1] Send `found` from `app/printshop/setup_wizard.py` when an offered model's serial doesn't match the saved model, and drop it for guests in `app/printshop/state.py` (`contracts/printer-state.md` `found`)
- [X] T020 [US1] On that switch only, relabel the print log's entries in `app/printshop/print_log.py`, unless the account's history has a printer of the old model (`research.md` "Installations already connected as another model")
- [X] T021 [US1] Show the wrong-model note and its one button in `web/src/printer/PrinterPanel.svelte` (`contracts/desk.md` "Setup")
- [X] T022 [US1] Skip the AMS step for a model with `own_ams` in `web/src/setup/Wizard.svelte`, with the line that its AMS is found by itself, and test it in `web/src/setup/setup.test.ts`
- [X] T023 [US1] Draw 9 and 7 bays in `web/src/printer/Ams.svelte` and `web/src/styles/desk.css`, in two zigzag rows with the even slots at the back, with a reading for each zone (`contracts/desk.md` "Printer panel")
- [X] T024 [US1] Route the tube from a bay in either row in `web/src/printer/tube.ts` and `web/src/printer/Tube.svelte`, with a test in `web/src/printer/tube.test.ts`
- [X] T025 [US1] Fit the taller AMS in the folded and home-screen layouts in `web/src/styles/fold.css` and `web/src/styles/home-screen.css`

**Checkpoint**: an H3C's and P3C's spools and print are tracked.

## Phase 4: User Story 2 - See the tools (P2)

**Goal**: every tool's number, size, material, filament and state, and the printing one's temperature.

**Independent Test**: reports with mixed sizes, an empty position and one tool printing, read on the
panel and the Equipment tab.

### Tests

- [X] T026 [P] [US2] Test in `tests/test_printer.py` the `tools` list: always 9 or 7 long, empty against unknown, the mounted tool by `id` below 16, type codes for standard, high flow, 2.85 mm, a cutter and an unknown letter, and `from` and `outside` never both
- [X] T027 [P] [US2] Test in `tests/test_printer.py` changed-only reports: one tool alone keeps the rest, a tool returned or taken out, and two never on the head at once
- [X] T028 [P] [US2] Test in `tests/test_maintenance.py` that `live.nozzle` is the mounted tool's through 20 tool changes, never a parked one's, and is left out with none mounted
- [X] T029 [P] [US2] Test in `web/src/printer/progress.test.ts` the label's tool and temperature, and none during a tool change

### Work

- [X] T030 [US2] Merge `device.nozzle.info` by `addr_id` and `vir_slot` by `id` in `merge_report` and `merge_device` in `app/printshop/printer.py` (`research.md` "The tools")
- [X] T031 [US2] Build `printer.tools` in `app/printshop/printer.py` (`contracts/printer-state.md` `printer.tools`)
- [X] T032 [US2] Take `live.nozzle` from the mounted tool in `live_readings` in `app/printshop/maintenance.py` (`contracts/printer-state.md` `printer.live`)
- [X] T033 [US2] Add the types to `web/src/types.ts`, and a row of tools centered under their slots, sharing the slots' grid, in `web/src/printer/Ams.svelte` and `web/src/styles/desk.css` (`contracts/desk.md` "Printer panel")
- [X] T034 [US2] Put "Tool 3, 220 °C" on the print's label in `web/src/printer/PrinterPanel.svelte` and `web/src/printer/progress.ts`, keeping its space during a tool change
- [X] T035 [US2] List each tool's size and material by number, and empty positions, on the Equipment tab in `web/src/equipment/Equipment.svelte`
- [X] T036 [US2] Measure that slots, labels and tools line up on a computer, a phone and both folded layouts, then show the owner the panel before and after

**Checkpoint**: nothing gives a parked tool's details as the printing one's.

## Phase 4b: User Story 6 - A minimal desk (P2)

**Goal**: one plain card in place of the desk, the default for these printers and there for all.

**Independent Test**: the same print and slots read on both desks, for an H3C, a P3C and a P2S.

- [x] T070 [P] [US6] Test in `web/src/desk/minimal.test.ts` which desk a device gets: by model until chosen, then by choice, and when the card is shown
- [x] T071 [US6] Keep the choice and whether the card was seen in `web/src/lib/prefs.svelte.ts`, and pick the default from the model's `tools` in `web/src/desk/minimal.ts`
- [x] T072 [US6] Build the card in `web/src/desk/MinimalDesk.svelte` and `web/src/styles/minimal.css`, reusing what a slot opens from `web/src/printer/SlotLabel.svelte` (`contracts/desk.md` "The minimal desk")
- [x] T073 [US6] Switch between the desks in `web/src/App.svelte`, with light and dark working on both
- [x] T074 [US6] Add "Minimal desk" to `web/src/shell/Settings.svelte` and the card to `web/src/desk/Whimsy.svelte`
- [x] T075 [US6] Measure and look at it on a computer, tablet, phone, sideways phone and both folds, printing, idle, paused, not connected, drying and fed from outside
- [x] T076 [US6] Show the owner the finished desk

**Checkpoint**: both desks say the same.

## Phase 5: User Story 3 - External AMS units alongside the built-in one (P3)

**Goal**: external units show as feeding tool 1 and are never confused with the built-in slots.

**Independent Test**: reports of a built-in AMS with an AMS 2 Pro and an AMS HT, and a print from each.

- [x] T037 [P] [US3] Test in `tests/test_printer.py`: up to four external units with `feeds` "tool1"; a print from external slot 1 marks that slot, not built-in slot 1; an empty built-in AMS beside a used external one reports nothing wrong
- [x] T038 [P] [US3] Test in `tests/test_tool_items.py` that external units are set up as accessories when reported, and the built-in one isn't
- [x] T039 [US3] Send `feeds` "tool1" for external units on a model with `tools` from `feeds` in `app/printshop/printer.py` (`contracts/printer-state.md` `printer.units[]`)
- [x] T040 [US3] Show "Tool 1" on them in `web/src/printer/Ams.svelte` and `web/src/types.ts`, and lay out a wide unit beside smaller ones in `web/src/printer/PrinterPanel.svelte` and `web/src/styles/desk.css`

**Checkpoint**: any mix of units shows, and the right slot is marked.

## Phase 6: User Story 4 - Equipment and upkeep that fit (P4)

**Goal**: tools as items, each printer's box, parts, orders, jobs and drawing. Then both are offered.

**Independent Test**: add each box, put a sixth tool on a P3C, import an order, read the jobs, then
switch to a P2S and back.

### Tests

- [x] T041 [P] [US4] Test in `tests/test_tool_items.py` how tools match a report: by `sn`, position, a spare, then new; no `sn`; two swapped positions; a changed `sn`; starter kit and first report together give nine, not eighteen
- [x] T042 [P] [US4] Test in `tests/test_tool_items.py`: mixed sizes stay on, a P3C's sixth tool takes nothing off, a full rack asks which to take off, tools never merge, one taken out keeps notes and hours, spare hotends are never on, and H3C to P2S and back restores positions
- [x] T043 [P] [US4] Test in `tests/test_web.py` that `sn` is in no state sent to the owner or a guest
- [x] T044 [P] [US4] Test in `tests/test_maintenance.py` both job lists: each warning code, dryer jobs on a P3C with and without a dryer and with the printer off, and "Lubricant grease" and "Grease for Toolhead" never standing in for each other
- [x] T045 [P] [US4] Test in `tests/test_orders.py`: an "H3C/P3C" hotend fits both, a P3C PrintTool is flagged on an H3C, a 256 mm plate doesn't fit an H3C, an "H2" plate gets a note, and the new names in `data-model.md` "Orders"
- [x] T046 [P] [US4] Test in `web/src/equipment/bambu.test.ts` and `web/src/equipment/equipment.test.ts` what "Add accessory" offers each printer, never the AMS 3H or 3P

### Work

- [x] T047 [US4] Add the kind `tool` to `app/printshop/accessories.py`: its fields, editing, positions, no merging, and coming off and back on a change of printer (`data-model.md` `Tool.fits`, `Tool.on`, `Tool.position`, `Tool.size`, `Tool.material`, `Tool.for_thick`, `Tool.was_on`)
- [x] T048 [US4] Follow reported tools in `app/printshop/accessories.py`, called from `receive` in `app/printshop/printer.py`. Save `hours` when a print ends or a tool comes off, not on every report (`data-model.md` `Tool.sn`, `Tool.hours`, `Tool.position`; `research.md` "Following a tool from report to Equipment")
- [x] T049 [US4] Take `sn` off every part in `app/printshop/state.py` (`data-model.md` `Tool.sn`, `contracts/printer-state.md` `parts[]`)
- [x] T050 [US4] Fill in stock and spares, and keep hotends off these printers in `fit_hotends`, in `app/printshop/models.py` and `app/printshop/accessories.py` (`data-model.md` `Model.stock`, `Model.spares`, `Model.hotends`)
- [x] T051 [US4] Add both job lists to `app/printshop/models.py` from `data-model.md` "Upkeep jobs" and `printer-notes.md` "Maintenance", saying which intervals are printshop's own
- [x] T052 [US4] Remember whether a dryer was last reported, in `care.json`, in `app/printshop/maintenance.py` (`research.md` "Humidity, temperature and drying")
- [x] T053 [US4] Recognize the new products and `P3C` in `app/printshop/order_parts.py`, toolhead grease before plain grease, and fit tools and plates in `app/printshop/order_import.py` (`data-model.md` "Orders", `Model.family`, `Model.bed`)
- [x] T054 [US4] Add the kind to the page: `web/src/types.ts`, `web/src/equipment/parts.ts`, `web/src/equipment/PartArt.svelte`, `web/src/equipment/PartEditor.svelte` and `web/src/orders/OrderReview.svelte` (`data-model.md` `Tool.position`, `Tool.for_thick`, `Tool.hours`)
- [x] T055 [US4] Turn the tools on the Equipment tab into cards in position order, with hours, in `web/src/equipment/Equipment.svelte` (`contracts/desk.md` "Equipment")
- [x] T056 [US4] Offer each printer its products and plates in `web/src/equipment/bambu.ts` and `web/src/equipment/AddPart.svelte` (`printer-notes.md` "Parts and accessories")
- [x] T057 [US4] Draw both towers, AMS and docks included, in `web/src/equipment/PrinterArt.svelte` and `web/src/styles/equipment.css`, true to `printer-notes.md` "How they look", with no lettering
- [x] T058 [US4] Stand the tower on the desk with the built-in AMS's readings in its label, and external units beside it, never on top, in `web/src/equipment/Setup.svelte` and `web/src/equipment/setup.ts`
- [x] T059 [US4] Show the owner the drawings, tool cards, "Add accessory" and upkeep, before and after, on a computer and a phone
- [x] T060 [US4] Set `offered` true for both in `app/printshop/models.py` and `web/src/lib/models.ts`, and test in `tests/test_setup.py` that the wizard takes them (`data-model.md` `Model.offered`)

**Checkpoint**: an owner of either can set up and use everything.

## Phase 7: User Story 5 - See both in the demo (P5)

**Goal**: a demo visitor can try either printer.

**Independent Test**: in the demo, finish the wizard as each, and go back to the filled demo.

- [x] T061 [US5] Test in `web/src/demo/setup.test.ts` a fresh start as each printer, and the filled demo unchanged on returning
- [x] T062 [US5] Play both in the demo: built-in AMS, tools and a tool change in `web/src/demo/server.ts`, parts and jobs in `web/src/demo/data.ts`, and picking and switching in `web/src/demo/setup.ts`
- [x] T063 [US5] Go through `specs/008-h3c-p3c-support/quickstart.md` "On the dev demo" for both, then show the owner setup and the finished desk

**Checkpoint**: everything can be tried without a printer.

## Phase 8: Polish

- [x] T064 [P] Name both, in beta, in `README.md` (FR-019)
- [x] T065 [P] Describe racks, the `tool` kind, built-in AMS units, jobs by hours and warnings, and the wrong-model note in `PRINTSHOP.md`
- [x] T066 Search `app/printshop/` and `web/src/` for places that still take an AMS to have at most four slots, or a printer to have one or two nozzles
- [x] T067 Check that the other five printers' states and looks are unchanged, by the tests and the dev demo (FR-017, SC-006)
- [x] T068 Run every check in `specs/008-h3c-p3c-support/quickstart.md`, look through what is staged for anything private, and land on `dev` once the owner has approved
- [ ] T069 When the owner chooses to release, write notes that say both are untried on hardware and ask H3C and P3C owners what they see (SC-007)

## Dependencies

- Phase 2 before everything. T002 before the tests that use its reports.
- US1 before US2 and US3: both build on its slots.
- US3 doesn't need US2, but both change `Ams.svelte` and `desk.css`, so one goes after the other.
- US4 needs US2's `printer.tools`, and turns both printers on at its end (T060).
- US6 needs US2, and comes before US3.
- US5 last, as it plays all of them.
- T034 and T035 need T031. T048 needs T047 and T031. T055 needs T054.

## Parallel opportunities

"[P]" tests in one file are independent of each other, but are written by one person at a time.

- Phase 2: T003 and T004.
- US1: T008 to T012. Then the server (T015 to T020) beside the page (T022 to T025).
- US2: T026 to T029.
- US3: T037 and T038.
- US4: T041 to T046. Then T051, T053 and T057, which touch different files.
- Polish: T064 and T065.

## Implementation strategy

1. **Phase 2** can land by itself: nothing new shows.
2. **MVP: US1**. Tracking works in tests, but isn't offered, so no owner gets half a printer.
3. **US2**, with its look approved early (T036), since the rest of the design follows it.
4. **US3**, then **US4**, which turns both on.
5. **US5** and polish, then a release when the owner wants one.

A real report from either printer, at any point, is first added to the tests' reports (T002) with
private details removed, and checked against `research.md` "Still unknown".
