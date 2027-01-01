---
description: "Tasks for projects in folders of folders"
---

# Tasks: Projects in Folders of Folders

**Input**: the documents in `specs/019-nested-projects/`

**Tests**: included, because the constitution requires them for every change in server or page logic.

**Where to work**: the `dev` worktree (`.claude/worktrees/dev`), on `next`, which is never pushed. Only made-up data is used. Nothing
reaches `dev` until the stories it needs are done and what can be seen of them is approved on the dev demo, since the owner's own
printshop runs `dev`.

**Each task ends with** `server/check.sh` passing for server changes, and `npm run check` and `npm test` in `web/` for page
changes. Commit after each one.

**Pictures**: how a group looks on the cart is chosen. The opened card, the list and choosing by typing are approved before their
page tasks (T031, T040, T041, T044) are started.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: different files and no unfinished dependency, so it can be done alongside others
- **[Story]**: the user story in [spec.md](./spec.md)
- `rules/…` and `printshop/…` are short for `server/rules/src/…` and `server/printshop/src/…`

## Phase 1: Setup

- [ ] T001 Add a helper that writes a made-up library of folders from a list of paths, with models that differ or are the same as asked, in `server/printshop/tests/support/mod.rs`
- [ ] T002 [P] Write a script that makes a library of 300 projects, up to three groups deep, with about 2,000 small models and a secret project at every depth, into a folder it's given, in `compare/large_library.py`. It refuses a folder that already has anything in it

## Phase 2: Foundational

**Goal**: a path is split by the project it's in, not at its first `/`. Every story needs it.

- [ ] T003 Add `project_of(tree, path)` to `rules/projects.rs`: the longest project that the path starts with, and the name inside it, or `""` for a loose file, with accents compared as `nfc`. Tests beside it
- [ ] T004 Use it in place of `split_path` wherever a path of a file in a project is split: `removed`, `printed_ideas` and `file` in `rules/view/projects.rs`, `favor` in `rules/projects.rs`, `carry_notes` in `printshop/projects.rs`, and `ProjectFolder::file`, `set_favorite`, `restore` and `new_link`'s callers in `printshop/folder.rs` and `printshop/projects.rs`. With a flat library every test and recording still passes

**Done when**: nothing splits a path at its first `/` to find a project.

---

## Phase 3: User Story 1 - Every project shows as itself (P1) 🎯

**Goal**: projects at any depth, each with all that a project at the top has.

**Independent test**: a made-up library with projects one, two and three groups deep: open each, mark it, write notes, print from it,
and compare with one at the top.

- [ ] T005 [P] [US1] Tests of which folders are projects, in `server/printshop/tests/projects.rs`: each case of FR-001 to FR-003, part folders with capitals, an iCloud placeholder for `project.json`, links and hidden folders, a stray picture in a group, an empty folder, the depth limit, and a flat library listed exactly as before
- [ ] T006 [US1] Find projects at any depth in `ProjectFolder::list` in `printshop/folder.rs`, by [research.md](./research.md) sections 1 and 2. A project's key is its path (data-model.md `Project.id`)
- [ ] T007 [US1] Collect folders with models that are too deep, in `printshop/folder.rs`, keep them in `rules/projects.rs`, and send them as `deep` in `rules/view/projects.rs`, empty for guests (data-model.md `Projects view.deep`)
- [ ] T008 [US1] Let `find` and `project` in `printshop/folder.rs` take a project's path, and `check_unused` look in the folder the project is in. Renaming on the page renames in place (FR-022) and passes whole paths to `ProjectRenamed`, in `printshop/projects.rs`
- [ ] T009 [US1] Add `project` to each usage line in `rules/usage.rs`, blank for guests wherever the file is (data-model.md `Usage line.project`), with tests
- [ ] T010 [US1] Serve the page for any number of names after `projects/` in `printshop/page.rs`, with its tests
- [ ] T011 [P] [US1] Write `web/src/projects/groups.ts` with `nameOf(id)`, `placeOf(id)` and `addresses(ids)` as in [http-and-page.md](./contracts/http-and-page.md), including `~2`, with tests in `web/src/projects/groups.test.ts`
- [ ] T012 [US1] Use them for a project's address in `web/src/lib/address.ts` and `web/src/projects/open.svelte.ts`, with tests in `web/src/lib/address.test.ts`. Addresses of top projects don't change (FR-013)
- [ ] T013 [US1] Show the name with its place wherever a project is named: `Drawer.svelte`, `ProjectCard.svelte` (its name box holds the name alone), `search.ts` (favorites), the menus in `Projects.svelte`, and toasts, all in `web/src/projects/` (FR-005)
- [ ] T014 [US1] Count usage by `project` in `web/src/filament/usage.ts`, with `types.ts` and `usage.test.ts`
- [ ] T015 [US1] Say which folders are too deep, in a banner like the iCloud one, in `web/src/projects/Projects.svelte`

**Done when**: the independent test passes, and a flat library looks as before.

## Phase 4: User Story 2 - Nothing secret gets out (P1)

**Goal**: guests see nothing of a secret project, whatever is around it. **Story 1 isn't released without this.**

**Independent test**: as a guest, libraries with a secret project at every depth, with things put in each folder above and below.

- [ ] T016 [P] [US2] Tests in `server/printshop/tests/projects.rs`: every case of [research.md](./research.md) section 6, asking for the view, files, saves, pictures, usage and the running print's name as a guest
- [ ] T017 [US2] Keep whether a `project.json` is there apart from an empty one, in `rules/projects/notes.rs` and `printshop/folder.rs`
- [ ] T018 [US2] Work out `secret` once for each project in `rules/view/projects.rs`: its own, unreadable, or inside a hidden one, and set `hidden_by` for the owner only (data-model.md `Project.secret`, `Project.hidden_by`). `GuestFiles` and `for_guests` already go by it
- [ ] T019 [US2] On a project's card, show why it's secret when that isn't its own setting, with the switch on and off limits, in `web/src/projects/ProjectCard.svelte` and `types.ts`

**Done when**: SC-006 holds for every library in the tests.

---

## Phase 5: User Story 4 - Sort folders and lose nothing (P2)

**Goal**: folders moved or renamed outside printshop keep everything. It comes before the groups on the page.

**Independent test**: note everything about a made-up library, move and rename projects and groups with the file system, and compare.

- [ ] T020 [P] [US4] Write a test for each row of the table in [contracts/moves.md](./contracts/moves.md), in `server/rules/tests/moves.rs`
- [ ] T021 [US4] Write `rules/projects/moves.rs`: the function of moves.md from what's remembered and what's there to a list of moves
- [ ] T022 [US4] Add `data/places.json` (data-model.md `places.files.seen`, `places.files.size`, `places.files.mtime`, `places.projects.notes`, `places.projects.secret`): a `File::Places` in `rules/shop.rs`, read and saved by `printshop/files.rs`, set aside if it can't be read, with tests in `server/printshop/tests/files.rs`
- [ ] T023 [US4] Apply the moves in a scan: saves joined, matched prints moved, notes carried, places updated, in `rules/shop.rs`, `rules/prints.rs`, `rules/projects.rs` and `printshop/projects.rs`. `Copies::record` adopts by contents only on the first run
- [ ] T024 [US4] Rename `places` along with saves and prints on `ProjectRenamed`, in `rules/shop.rs`
- [ ] T025 [US2] Hide a project without a `project.json` that holds a file last seen in a hidden one, and record it at the new path after a move, in `rules/view/projects.rs` and `rules/projects/moves.rs`, with the case of a sync that brings `project.json` last in `server/printshop/tests/projects.rs`. The card says it was moved (`hidden_by` is `"moved"`)
- [ ] T026 [US4] Close a card whose project's folder moved away, as for a deleted one, and check a group's rename with a card open, in `web/src/projects/ProjectCard.svelte`

**Done when**: the independent test passes for SC-005, also with the new folder written before the old one is removed.

---

## Phase 6: User Story 3 - Open a group (P2)

**Goal**: groups on the cart, each opening as a card, and the way back.

**Independent test**: from the top to a project three groups deep and back with Back, with the place on the card, and with a link in a
new tab.

- [ ] T027 [P] [US3] Add what's directly in a group, its count, whether something in it prints, and its place in the order, to `web/src/projects/groups.ts` (data-model.md `Group.id`, `Group.count`, `Group.printing`, `Group.place in the order`), with tests for FR-015, FR-016 and a guest's library
- [ ] T028 [P] [US3] Put cards on top of cards: a trail in `web/src/lib/dialog.svelte.ts` that keeps each card's scroll position, and stepping back several at once in `web/src/lib/back.ts`, with tests in `web/src/lib/back.test.ts` ([research.md](./research.md) section 10)
- [ ] T029 [US3] Make the group drawer in `web/src/projects/GroupDrawer.svelte` from `mockups/GroupDrawer.svelte`, look `a`: up to three models behind one glass front and a brass-edged label, in the light and with the lamp off, on a computer and a phone. Without WebGL the front is plain, and a model with no picture is left out
- [ ] T030 [US3] Put groups among the drawers in `web/src/projects/Cart.svelte` and `Projects.svelte`, and make only the drawers of the cart in view and those beside it (SC-002)
- [ ] T031 [US3] Make the group's card in `web/src/projects/GroupCard.svelte`: its name, its place with each group a button, and a cart only as tall as what's in it
- [ ] T032 [US3] Open groups by their address, and a group and a project by a link, in `web/src/lib/address.ts` and `web/src/projects/open.svelte.ts`
- [ ] T033 [US3] Take `group` in `POST /api/project/new` in `printshop/projects.rs`, with `new_group`, refused as in [http-and-page.md](./contracts/http-and-page.md), with tests
- [ ] T034 [US3] Start New project in the open group, with a choice of the top, a group or a new one, in `web/src/projects/NewProject.svelte` and `web/src/shell/Header.svelte`
- [ ] T035 [US3] Put projects in groups in the demo, two with the same name, in `web/src/demo/data.ts` and `server.ts` (FR-032), keeping `PRINTING` and `EARLIER` paths right
- [ ] T036 [US3] Build the dev demo with `./dev-site.sh` for the owner to try stories 1 to 4. **Ask first** before anything goes to `dev`

**Done when**: the independent test passes and the owner approves it.

---

## Phase 7: User Story 5 - Find one among hundreds (P3)

**Independent test**: in a made-up library of 300 projects, find one by name, one by group and one by a filament in it.

- [ ] T037 [US5] Search a project's place too, in `web/src/projects/search.ts`, with tests in `search.test.ts` (FR-024)
- [ ] T038 [US5] With a search or status filter, show projects from every depth and no groups, each with its place, and say how many were found, in `web/src/projects/Projects.svelte` and `Drawer.svelte` (FR-025). `/` already goes to the search box

**Done when**: the independent test passes.

## Phase 8: User Story 6 - Look through all of it (P3)

**Independent test**: switch to the list with 300 projects, scroll to the last, open it, close it, reload.

- [ ] T039 [P] [US6] Keep the choice of carts or list in this browser, carts at first, in `web/src/lib/prefs.svelte.ts`
- [ ] T040 [US6] Add the switch beside the search box in `web/src/projects/Projects.svelte`, reachable by keyboard and named for screen readers
- [ ] T041 [US6] Write `web/src/projects/ProjectList.svelte` from `mockups/Mock.svelte`: picture, name, place, status and last print, `content-visibility: auto`, pictures loaded when near (FR-027)
- [ ] T042 [US6] Check `web/src/projects/ProjectList.svelte` on the dev demo: closing a project leaves the list where it was, on a computer and a phone, and that it follows the motion settings

**Done when**: the independent test passes.

## Phase 9: User Story 7 - Choose by typing (P3)

**Independent test**: with 300 projects, move a loose file into a grouped one and match a print to a file, using only the keyboard.

- [ ] T043 [P] [US7] Write what's offered, also before anything is typed, in `web/src/projects/choose.ts`, with tests: for a loose file the first projects in the usual order; for a print the files whose names share words with it, then those changed last before it started
- [ ] T044 [US7] Write `web/src/projects/Chooser.svelte` from `mockups/Mock.svelte`: a text box with a list, by mouse, touch and keyboard, as an ARIA combobox, with New project or None of these always last
- [ ] T045 [US7] Use it for both menus in `web/src/projects/Projects.svelte` (FR-028)
- [ ] T046 [US7] Check `web/src/projects/Chooser.svelte` on a phone: its list stays above the keyboard, and that matching a print among 2,000 files takes under 10 seconds (SC-008)

**Done when**: the independent test passes.

## Phase 10: User Story 8 - Move a project on the page (P4)

**Independent test**: nothing offers it at first. Turned on, move a made-up project into a group, into a new one and back to the top,
and compare everything about it.

- [ ] T047 [P] [US8] Add `move_projects`, off at first, to `rules/settings.rs` and the state's settings, with tests (data-model.md `Settings.move_projects`)
- [ ] T048 [US8] Move with `group` in `POST /api/project/edit` in `printshop/projects.rs`: one rename, refused as in http-and-page.md and [research.md](./research.md) section 12, then `ProjectRenamed`. Tests in `server/printshop/tests/projects.rs` for each refusal, and that nothing changed
- [ ] T049 [US8] Add the setting to `web/src/shell/Settings.svelte`, under "On every device", and the choice of group to `web/src/projects/ProjectCard.svelte`, using the one from New project
- [ ] T050 [US8] Do both in the demo's `web/src/demo/server.ts`

**Done when**: the independent test passes.

---

## Phase 11: Polish

- [ ] T051 [P] Describe projects in folders, groups, following moves and `places.json` in `PRINTSHOP.md`, and say in "Working on a print project" that a `project.json` goes in the project's own folder only
- [ ] T052 [P] Say in `README.md` that projects can be sorted into folders
- [ ] T053 List each wanted difference from the Python server in `compare/accepted.json` with its reason, and run `compare/run.py`, `compare/visitors.py` and `compare/update.sh`
- [ ] T054 With `compare/large_library.py`, check SC-001, SC-002, SC-003 and SC-006 as in [quickstart.md](./quickstart.md), on the Mac and a phone
- [ ] T055 Build the dev demo for the owner to try stories 5 to 8
- [ ] T056 Draft the release notes in `specs/019-nested-projects/release-notes.md`: what's new, the warning about going back to 1.7.0 with secret projects in groups, credit to the pull request's author, and a request to try a large library (SC-009). **Ask first** before a release

## Dependencies

- Phase 2 before every story.
- US1 and US2 ship together.
- T025 is story 2's, but needs story 4's `places.json`, so story 2 is only complete after it.
- US4 needs US1. US3 needs US1 and US2.
- US5, US6 and US7 need US3's `groups.ts` and nothing of each other.
- US8 needs US3 (the choice of group) and US4 (following what moved).

## What can be done alongside

- T001 and T002.
- T011 beside the server's T005 to T010.
- T020 beside T022.
- T027 and T028.
- US5, US6 and US7 beside one another, though they all touch `Projects.svelte`, so one at a time is simpler.

## Order to build in

1. **First**: Phases 1 to 4. A sorted library shows every project, and nothing secret gets out. There's little to see, and it rests
   on tests.
2. **Then**: Phases 5 and 6. Folders can be sorted without losing anything, and groups are on the page. The first trial on the dev
   demo, and the first point that could be released.
3. **Then**: Phases 7 to 9, for large libraries.
4. **Last**: Phase 10, which is off unless asked for.
