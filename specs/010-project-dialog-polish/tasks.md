---
description: "Tasks for a smoother project dialog and better favorite marks"
---

# Tasks: A Smoother Project Dialog and Better Favorite Marks

**Input**: the documents in `specs/010-project-dialog-polish/`

**Tests**: included for the folding logic, because the constitution requires them for a change in page logic. The rest is judged
by measuring and looking.

**Where to work**: the dev worktree (`.claude/worktrees/dev`), on `next`. Each story is tried on the dev demo (`./dev-site.sh`)
with before and after pictures. Nothing lands on `dev` until the owner approves.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: different files and no unfinished dependency, so it can be done alongside others
- **[Story]**: the user story in [spec.md](./spec.md)

## Phase 1: Setup

- [X] T001 Run `npm run check` and `npm test` in `web/` to record a passing start
- [X] T002 Take the "before" pictures and list every action in the dialog, for the owner and for a guest, as `specs/010-project-dialog-polish/quickstart.md` (Setup) says. Keep them outside the repository
- [X] T003 Keep a timing rig for WebKit and Chromium outside the repository, and time opening a version right after loading, for the 3.3 s stall in `specs/010-project-dialog-polish/research.md` (section 1). If it's real, record its cause there

## Phase 2: Foundational

**Goal**: the one bookmark shape, which the dialog's top and every favorite mark need.

- [X] T004 Make `web/src/projects/Bookmark.svelte` with the shape as `outline` and `filled`, and the one gold in `web/src/styles/favorites.css` (plan.md, Design 3)

## Phase 3: User Story 1 - Leave a project from anywhere in it (P1)

**Goal**: the name, bookmark and Close stay in view, with Close in the corner.

**Independent test**: scroll a long project to its end and close it with one click, at 375, 768 and 1280 wide. The cross ends on
the content's right edge, within 1 px.

- [X] T005 [US1] Make `web/src/projects/CardTop.svelte`: a bar that stays, with the title, `FavoriteButton` and a 40 px round Close named "Close", and the picture and details that scroll away. Keep `#pcover .mat`, `#dt` and the first focus (plan.md, Design 2)
- [X] T006 [US1] Use it in `web/src/projects/ProjectCard.svelte`, with renaming as it is, and `ErrorLine` at the bar's lower edge
- [X] T007 [US1] Use it in `web/src/projects/LooseCard.svelte`
- [X] T008 [US1] Style the bar in `web/src/styles/projects.css`: opaque paper, edges on the content's, the hairline and the title sliding left once the picture is gone, one line at phone width, and `scroll-padding-top` on the dialog
- [X] T009 [US1] Remove the old `.phb` placing from `web/src/styles/favorites.css` and `projects.css`, and give `web/src/filament/UsageCard.svelte` the same Close
- [X] T010 [US1] Fit the bar to a folded phone in `web/src/styles/view-3d.css` (`data-pose="laptop"`) and check the book pose
- [X] T011 [US1] Go through quickstart.md, part 1, measuring the edges, and show before and after pictures

## Phase 4: User Story 2 - Versions open smoothly (P1)

**Goal**: a version unfolds and folds in one movement, in every browser.

**Independent test**: time it in WebKit and Chromium: under 0.4 s, no jump, the clicked row moves 0 px, and a second click turns
it around.

- [X] T012 [US2] Test in `web/src/lib/fold.test.ts`: where a fold starts and ends when it's new and when it's turned around, and how much room to hold as the page gets shorter and as it's scrolled up. See them fail
- [X] T013 [US2] Write `web/src/lib/fold.ts`: the height over 0.34 s, turning around midway, the closed state set before the animation lets go, room held at the end, and at once with `prefs.reduced` (plan.md, Design 1)
- [X] T014 [US2] Use it in `web/src/projects/VersionRow.svelte`. A version open from the start, or opened by the browser's search, is simply open
- [X] T015 [US2] Remove `::details-content` and `interpolate-size` from `web/src/styles/projects.css`, and turn the arrow from the click
- [X] T016 [US2] Go through quickstart.md, part 2, with the rig in both engines and all three motion settings, and record the times in `specs/010-project-dialog-polish/research.md`

## Phase 5: User Story 3 - A ribbon that belongs on the drawer (P1)

**Goal**: a cloth ribbon folded over the front's top edge, moving and dimming with it.

**Independent test**: look at favorite drawers with orange, gray and yellow models, lamp on and off, still and sliding open.

- [X] T017 [US3] Add `cloth` to `web/src/projects/Bookmark.svelte`: the lit fold, the shaded tail, the darker edge and the shadow, all in the drawing
- [X] T018 [US3] Put it inside the front (`.ft`) in `web/src/projects/Drawer.svelte`, in place of `Ribbon`
- [X] T019 [US3] Place it in `web/src/styles/favorites.css`, clear of the handle, photo and label at every column width, and dim it with the lamp as the taped photo is
- [X] T020 [US3] Go through quickstart.md, part 3, steps 1, 2 and 4, and show enlarged before and after pictures. Expect a round or two

## Phase 6: User Story 4 - Calmer actions under a version (P2)

**Goal**: one main action, quieter others, and two switches.

**Independent test**: carry out every action on T002's list, for the owner and for a guest.

- [X] T021 [US4] Rearrange the actions in `web/src/projects/VersionRow.svelte`: the main one, the quiet ones, and "Favorite" as a switch, and the drawer's model chosen in `web/src/projects/DrawerModel.svelte` (plan.md, Design 4)
- [X] T022 [US4] Remove the `labeled` button from `web/src/projects/FavoriteButton.svelte`, and share its saving with the switch
- [X] T023 [US4] Style them in `web/src/styles/projects.css`, lined up with "How it printed" and "Part", and remove `.bmw` from `favorites.css` and `.dbtn` from `maintenance.css` if nothing else uses it
- [X] T024 [US4] Go through quickstart.md, part 4, and show before and after pictures

## Phase 7: User Story 5 - One bookmark everywhere (P2)

**Goal**: every favorite mark is the same ribbon.

**Independent test**: enlarged pictures of all the marks side by side: one shape, one gold.

- [X] T025 [P] [US5] Use `cloth` over the card's top edge in `web/src/projects/Favorites.svelte`
- [X] T026 [P] [US5] Use `outline` and `filled`, at one size, in `web/src/projects/FavoriteButton.svelte`, which the loose files' rows use too
- [X] T027 [US5] Use `filled` in `web/src/projects/VersionRow.svelte`, centered with the rating and the arrow
- [X] T028 [US5] Delete `web/src/projects/Ribbon.svelte` and the `.rib` rules in `web/src/styles/favorites.css`
- [X] T029 [US5] Go through quickstart.md, part 3, step 3, and show the marks side by side

## Phase 8: Polish

- [X] T030 [P] Update `PRINTSHOP.md`: folding's `height` as a listed exception under "Pictures and speed" and why, the one shape under "Favorites", and the dialog's bar
- [ ] T031 Check the edge cases in spec.md and the folded phone and keyboard in quickstart.md, part 5
- [X] T032 Run `npm run check` and `npm test` in `web/`, then `./dev-site.sh`, and look at the finished dialog, drawers and Favorites
- [X] T033 The owner tries it in Safari on the dev demo and approves (SC-007 in `specs/010-project-dialog-polish/spec.md`)

## Dependencies

- T001 to T004 come first. T030 to T033 need every story.
- User Stories 1, 2 and 3 don't depend on each other.
- User Story 4 follows User Story 2, since both change `VersionRow.svelte`.
- User Story 5 follows User Story 3, which makes `cloth`, and User Story 4, which changes `FavoriteButton.svelte` and
  `VersionRow.svelte`.

**Parallel**: T012 and T013 (new files) alongside User Story 1. T017 and T018 alongside User Stories 1 and 2. T025 alongside T026.
Changes to `projects.css` and `favorites.css` go one at a time.

**Smallest useful version**: User Stories 1 and 2, the two causes of the clunky feeling. User Story 1 alone puts Close right.

**Order**: by phase, with pictures at the end of each, so a change of direction costs one story at most.
