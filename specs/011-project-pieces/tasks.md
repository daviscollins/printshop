---
description: "Tasks for projects made of pieces"
---

# Tasks: Projects Made of Pieces

**Input**: the documents in `specs/011-project-pieces/`

**Tests**: included, because the constitution requires them for a change in server or page logic. Within a story they come first,
and are seen to fail.

**Where to work**: the dev worktree (`.claude/worktrees/dev`), on `next`. Each story is tried on the dev demo (`./dev-site.sh`)
with before and after pictures. Nothing lands on `dev` until the owner approves.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: different files and no unfinished dependency, so it can be done alongside others
- **[Story]**: the user story in [spec.md](./spec.md)

## Phase 1: Setup

- [X] T001 Check that `next` is level with `dev`, leave the uncommitted change to `specs/006-filament-usage/research.md` there alone, and bring `specs/011-project-pieces/` into the worktree
- [X] T002 Record a passing start: the server's tests, and `npm run check` and `npm test` in `web/`, as `specs/011-project-pieces/quickstart.md` (Setup) says
- [X] T003 Take the "before" pictures and list every action in an open row, for the owner and for a guest, as `specs/011-project-pieces/quickstart.md` (Setup) says. Keep them outside the repository

## Phase 2: Foundational

**Goal**: the new names in the code, with nothing different to see. Every story builds on them.

- [X] T004 Change the names in the server: `parts` to `pieces` and `versions` to `files` in `app/printshop/project_view.py`, starting with `GuestFiles` and its test in `tests/test_projects.py`, so that what guests may open is checked throughout
- [X] T005 Change them in the page: `ProjectPart` to `Piece` and `Version` to `ModelFile` in `web/src/types.ts`, and everything that uses them in `web/src/projects/`, `web/src/viewer/Stage.svelte` and `web/src/demo/{data,server,server.test}.ts`. Printer parts (`Part`) and `openProject`'s behavior stay
- [X] T006 Rename `web/src/projects/VersionRow.svelte` to `FileRow.svelte`, with its uses
- [X] T007 Run all the checks, and compare the demo with T003's pictures: no difference

## Phase 3: User Story 1 - See what a project is made of (P1)

**Goal**: a project is a list of pieces. One file is one row; several are under one heading.

**Independent test**: on the demo, "chess set" is one row for each piece and "headphone stand" is one piece with two files.
In the tests, the projects of the spec's table give the pieces it lists.

- [X] T008 [US1] Test the sorting in `tests/test_projects.py`, replacing the tests of `group` and `version_label`: made-up names in the form of each project in the spec's table, the edge cases about names, a restored file, a new file beside recorded ones, two pieces that would get one name, labels, and the same result in any order
- [X] T009 [US1] Write the rule in `app/printshop/model_names.py`: `group(paths, recorded)` and `file_label`, by the steps in `data-model.md` (How files become pieces), with every supported printer among the marks (plan.md, Design 1)
- [X] T010 [US1] Use it in `app/printshop/project_view.py`: `Piece.name`, `Piece.files`, `Piece.front` and `ModelFile.label` as `data-model.md` (What the page gets) defines them, and `Project.cover` by the paragraph on the drawer's model there. Until T027, `current` keeps coming from printshop's own pick
- [X] T011 [P] [US1] Give `web/src/demo/data.ts` and `web/src/demo/server.ts` the same pieces, `front` and labels the server would make, with "chess set" as several pieces and "headphone stand" as one with two files
- [X] T012 [US1] In `web/src/projects/ProjectCard.svelte`, show a piece with one file as only its row, and one with several under its heading with "4 files". Open the `front` of a project's only piece at the start
- [X] T013 [US1] Space them in `web/src/styles/projects.css`, so single rows next to each other read as one list, with all edges lined up
- [X] T014 [US1] Count pieces, or files when there's one piece, in one helper in `web/src/projects/projects.ts` with a test in `web/src/projects/search.test.ts`, used by `Drawer.svelte`, `ProjectCard.svelte` and `search.ts`
- [X] T015 [US1] Take "version" out of the words on the page: `FileRow.svelte`, `DrawerModel.svelte`, `Projects.svelte` and `projects.ts` in `web/src/projects/`, and `web/src/viewer/Stage.svelte`. `versionName` becomes `fileName`, without "Original"
- [X] T016 [US1] Go through quickstart.md, part 1, measuring the edges, and show before and after pictures

## Phase 4: User Story 2 - Put files together or apart (P1)

**Goal**: a wrong guess is put right in two clicks, and stays right.

**Independent test**: group two files of "chess set", split them, reload and add a file. Both choices hold.

- [X] T017 [US2] Test the choices in `tests/test_projects.py`: `join`, `alone` and `name`, everything `contracts/project-pieces.md` says is refused, files added and removed afterwards, taking out the file that ties others together, a file renamed in Finder, one moved to another project, unknown fields in `project.json` kept, and no model file touched
- [X] T018 [US2] Test in `tests/test_web.py` that a guest is refused at `/api/project/piece`
- [X] T019 [US2] Write `Projects.set_piece` in `app/printshop/projects.py` by `contracts/project-pieces.md`: `part` for every file of the pieces touched, in one write, within the limits `data-model.md` sets for `Piece.name`, and the marks by its table under Marks. Take `part` out of `edit_file`
- [X] T020 [US2] Leave `part` and `current` behind in `carry_notes` in `app/printshop/projects.py` when a file moves to another project
- [X] T021 [US2] Add the route `/api/project/piece` to `app/printshop/web.py`
- [X] T022 [P] [US2] Answer it in `web/src/demo/server.ts`, with a test in `web/src/demo/server.test.ts`
- [X] T023 [US2] In `web/src/projects/FileRow.svelte`, replace the "Part" field with the "Piece" menu: the project's pieces and "New piece". Leave it out for a project with one file, and show guests nothing to change. Keep the row open and in view when its piece changes
- [X] T024 [US2] Rename a piece in `web/src/projects/ProjectCard.svelte`: the heading of one with several files is a field that looks like text, and a piece with one file has a "Name" field in its open row. Remove the `parts` list of suggestions
- [X] T025 [US2] Go through quickstart.md, part 2, and show Stories 1 and 2 together, with before and after pictures. Settle the look of single rows and the place of "Name" with the owner

## Phase 5: User Story 3 - Know which file to print (P2)

**Goal**: the owner marks the one to print, and printshop never does.

**Independent test**: in "headphone stand", mark the older file, reload, and find it first in its piece, in the drawer and in 3D.

- [ ] T026 [US3] Test the marks in `tests/test_projects.py`: each line of the table under Marks in `data-model.md`, none without the owner, today's `current` honored, two marks in one piece, and `Piece.front` with and without a mark or a failed print. This replaces `test_the_newest_version_that_worked_is_current`
- [ ] T027 [US3] In `app/printshop/project_view.py`, make `ModelFile.current` only the owner's mark and put the marked file first in `Piece.files`, both as `data-model.md` (What the page gets) defines them
- [ ] T028 [US3] In `edit_file` in `app/printshop/projects.py`, find the piece's other files on the server, clear their marks, and take a mark off with `current: false`. Drop `siblings`
- [ ] T029 [P] [US3] Do the same in `web/src/demo/server.ts`, with a test in `web/src/demo/server.test.ts`
- [ ] T030 [US3] In `web/src/projects/FileRow.svelte`, show "Print this one" for "Current", with "Mark to print" and "Take the mark off". In `DrawerModel.svelte`, say "Follows the one to print"
- [ ] T031 [US3] Start with the project's `front` in `web/src/viewer/Stage.svelte` where nothing else was asked for
- [ ] T032 [US3] Go through quickstart.md, part 3, and show before and after pictures

## Phase 6: User Story 4 - Compare without being told a story (P3)

**Goal**: differences name the file they're compared with.

**Independent test**: open a file with differences and read which file they're with. A piece with one file shows none.

- [ ] T033 [US4] Test in `tests/test_projects.py` that differences name the file before by date, and that a piece with one file has none
- [ ] T034 [US4] Send `ModelFile.changes` as `data-model.md` (What the page gets) defines it, from `app/printshop/project_view.py` and `web/src/demo/{data,server}.ts`
- [ ] T035 [US4] Head them "Different from" and the file's label in `web/src/projects/FileRow.svelte`, with "instead of" for "was"
- [ ] T036 [US4] Go through quickstart.md, part 4, and show before and after pictures

## Phase 7: Polish

- [X] T037 [P] Update `PRINTSHOP.md`: always record `part` for a new file of an existing piece, how files are sorted, the mark, the drawer's model, and the files renamed here
- [X] T038 [P] Say pieces for versions of a model in `README.md` and `web/src/demo/Welcome.svelte`
- [ ] T039 Search the page and the documents for "version" and "part" where a model file or a piece is meant (SC-005)
- [ ] T040 Go through quickstart.md, part 5, and the edge cases in spec.md, and compare the actions with T003's list (SC-003)
- [X] T041 Go through quickstart.md, part 6: `./preview.sh` against the spec's table, only looking, with the projects folder unchanged (SC-001, SC-002, SC-006)
- [ ] T042 Run every check once more, then `./dev-site.sh`. The owner tries it in Safari on the dev demo and approves (SC-007)

## Dependencies

- Phases 1 and 2 come first. Phase 7 needs every story that's going out.
- User Story 2 needs User Story 1's sorting (T009, T010).
- User Story 3 needs User Story 1's `front` (T010), and follows User Story 2, since both change `projects.py` and `FileRow.svelte`.
- User Story 4 needs only User Story 1's labels (T010), but changes `FileRow.svelte` too, so it goes last.

**Parallel**, once what it needs is there: T011 beside T012 to T014. T022 beside T019 to T021. T029 beside T027 and T028. T037 beside
T038. Changes to `FileRow.svelte`, `projects.py` and `tests/test_projects.py` go one at a time.

**Smallest useful version**: User Stories 1 and 2, in one release. User Story 1 alone removes the confusion, but leaves files that
belong together apart with no easy way to join them.

**Order**: by phase, with pictures at the end of each story. If only the first two stories go out, T037 to T042 are done for those.
