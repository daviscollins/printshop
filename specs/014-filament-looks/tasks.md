---
description: "Task list for filament colors and glitter on the spool card"
---

# Tasks: Filament Colors and Glitter on the Spool Card

**Input**: [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md), [data-model.md](./data-model.md),
[contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Tests**: included, as the constitution asks for them with any change in server or page logic.

**Where**: all work happens in the worktree `.claude/worktrees/dev` (branch `next`, never pushed). Paths below are from
its root. Server tests: `docker run --rm -v "$PWD:/src:ro" -w /src printshop:local python -B -m unittest discover tests`.
Page checks: `npm run check && npm test` in `web/`.

## Phase 1: Setup

- [x] T001 Bring `next` up to `dev`, copy the uncommitted `specs/014-filament-looks/` from the main folder into the worktree, and run the server tests and page checks to see they pass before any change
- [x] T002 Take "before" pictures from the dev demo (`./dev-site.sh`) of the shelf, a spool card, the add step and a project card, into the scratchpad

## Phase 2: Foundational (blocks every story)

**Goal**: a look can be saved, sent and laid over the data. Nothing looks different yet.

- [x] T003 [P] Write failing tests in `tests/test_library.py`: a look is saved under its filament key with and without a color name, trimmed and lowercased; a malformed one is refused and nothing saved; unknown keys are dropped; saving without `look` leaves `looks` alone; `reset` removes it and writes `hex`/`clear` to every spool of the filament; `look` with `reset` is refused; a rename keeps the old entry
- [x] T004 In `app/printshop/library.py`: trim in `kind_of`; add `clean_look()` enforcing data-model.md `Look.hex`, `Look.split`, `Look.finish`, `Look.glitter`, `Look.specks`, `Look.shimmer`, `Look.clear`, `Look.fiber`; handle `look` and `reset` in `edit()` as contracts/http-api.md says, under `looks` in the data (T003 passes)
- [x] T005 In `app/printshop/state.py`: add `look` to each spool view that has one and `looks` to `state()`, and remove `looks` in `guest_state`; test both in `tests/test_web.py`
- [x] T006 [P] In `web/src/types.ts`: add `Look.split`, `finish`, `glitter`, `specks`, `shimmer`, `fiber`, `Spool.look`, `Spool.given`, `ServerState.looks` and `CatalogColor.code`
- [x] T007 [P] Create `web/src/filament/shipped.ts` with glitter colors for every PLA Galaxy and PLA Sparkle color and speck colors for both PLA Marble colors in `web/demo/public/catalog.json`, judged from Bambu's product photos and marked for the owner to check
- [x] T008 Write failing tests in `web/src/filament/looks.test.ts` for data-model.md "Drawn look, in order": saved over shipped, side by side from code `T`, metallic and fiber from the name, white glitter for an empty Galaxy or Sparkle list, `given` keeps the server's colors, the key matching `library.kind_of`
- [x] T009 Create `web/src/filament/looks.ts` with `kindOf`, `lookOf` and `dress` (spools, slots, usage lines), per data-model.md (T008 passes); project `have` needs none, as the server sends its look (T025)
- [x] T010 Apply `dress` in `web/src/store.svelte.ts` to state and projects, again when the catalog arrives, and to usage where `web/src/filament/used.svelte.ts` loads it
- [x] T011 In `web/src/demo/server.ts`: keep `looks`, send `look` and `looks`, take `look` and `reset` on `/api/spool`; test in `web/src/demo/server.test.ts`
- [x] T012 [P] In `web/src/demo/data.ts`: add made-up spools so the demo has Dawn Radiance, Blue Hawaii, Nebulae, a Sparkle, White Marble, a Metal and another brand's multi-color one (FR-016)

**Checkpoint**: tests pass and the demo looks as before.

## Phase 3: User Story 1 - The card shows and edits every color (P1) 🎯 MVP

**Goal**: every color is on the card, editable, and drawn gradient or side by side.

**Independent test**: change one color of Dawn Radiance, save, reopen: the other three are unchanged and the shelf
matches. Blue Hawaii is half and half.

- [x] T013 [P] [US1] Write failing tests in `web/src/filament/paint.test.ts`: gradient as today, side by side as equal hard stops in order, one color unchanged
- [x] T014 [US1] In `web/src/filament/paint.ts`: honor `split` in `paint()`; add `fill()` for swatches and bars and `stops()` for SVG drawings (T013 passes)
- [x] T015 [US1] Use `fill()`/`stops()` in `web/src/printer/Ams.svelte`, `LiteStand.svelte`, `MinimalSlot.svelte`, `web/src/equipment/AmsArt.svelte`, `TowerArt.svelte`, `web/src/filament/usage.ts`, `UsageCard.svelte`, `SpoolPast.svelte` and `BoxArt.svelte`; check `web/src/viewer/palette.ts` gets the look's colors and keeps its blend
- [x] T016 [US1] Create `web/src/filament/LookFields.svelte`: a color square per color, reordering by drag and arrow keys; add and remove (one to eight) and the Gradient / Side by side switch only where contracts/spool-card.md allows
- [x] T017 [US1] In `web/src/filament/SpoolCard.svelte`: replace the single picker with `LookFields`, preview every change, send `look` only when touched and `hex` only when a catalog color or the material changed it

**Checkpoint**: US1 works on the demo on its own.

## Phase 4: User Story 2 - Glitter has its own color (P2)

**Goal**: colored glitter, specks and metallic shimmer, shipped and editable.

**Independent test**: an untouched Nebulae spool shows colored glitter; changing it on the card changes the drawing.

- [x] T018 [P] [US2] Extend `web/src/filament/paint.test.ts`: finish sets the shine; glitter, specks, shimmer and fiber give their layers; an untouched single-color spool that isn't Marble or Metal is unchanged (FR-013)
- [x] T019 [US2] In `web/src/desk/textures.ts`: paint fleck tiles per kind and color set, once each: glitter round and bright, metallic many and tiny, specks irregular and dull, white glitter as today's tile
- [x] T020 [US2] In `web/src/filament/paint.ts`, `SpoolArt.svelte` and `web/src/styles/shelves.css`: pass the layers to the spool as a style in place of the single `--glitter` layer, and take shine from data-model.md `Look.finish` (T018 passes)
- [x] T021 [US2] In `web/src/filament/LookFields.svelte`: glitter, specks and shimmer squares for the filaments contracts/spool-card.md names, within data-model.md `Look.glitter`, `Look.specks`, `Look.shimmer`
- [x] T022 [US2] In `web/src/filament/LookFields.svelte`: for other brands add the Finish select, See-through and Fiber flecks, per data-model.md `Look.finish`, `Look.clear`, `Look.fiber`

**Checkpoint**: glitter, specks and metallic are easy to tell apart on the shelf.

## Phase 5: User Story 3 - Set it once for a filament (P2)

**Goal**: one change reaches every spool of a filament, stays, and can be reset.

**Independent test**: change one of two spools of a filament; both change, and a third added later matches.

- [x] T023 [P] [US3] Add to `tests/test_spool_sync.py`: a look survives printer and cloud syncs, and matching still uses the given colors
- [x] T024 [P] [US3] Add to `tests/test_projects.py`: `have` is found and colored by the look's first color
- [x] T025 [US3] In `app/printshop/project_view.py`: `find_stock` compares and returns the look's colors where a spool has one (T024 passes); do the same in `web/src/demo/server.ts`
- [x] T026 [US3] In `web/src/filament/SpoolCard.svelte`: say how many other spools a changed look will change; offer Reset when a look is saved, or a listed Bambu spool's colors differ from the list (FR-009), sending `reset` with the list's `hex` and `clear`
- [x] T027 [US3] In `web/src/filament/SpoolCard.svelte` and `OrderReview.svelte` (in `web/src/orders/`): show the look of the filament being typed, picked or ordered, from `looks`

**Checkpoint**: US3 acceptance scenarios pass on the demo.

## Phase 6: User Story 5 - Pick from lists, don't type (P2)

**Goal**: brand, material and Bambu color come from lists, with Other and Not listed.

**Independent test**: change a Bambu spool's material and color and add an unlisted brand, typing only the brand.

- [x] T028 [P] [US5] Add to `web/src/filament/materials.test.ts`: the brand list (Bambu Lab, shelf brands, well-known, no repeats), which material list a brand gets, and that unlisted values are kept
- [x] T029 [US5] In `web/src/filament/materials.ts`: the brand and material lists (T028 passes)
- [x] T030 [P] [US5] Create `web/src/filament/ColorList.svelte`: a button with swatch and name opening radio buttons of the material's colors and "Not listed"; keyboard, Escape and focus return
- [x] T031 [US5] In `web/src/filament/SpoolCard.svelte`: brand and material selects with Other and Not listed text fields, `ColorList` in place of the swatch row, color name field only where contracts/spool-card.md has one; changing brand or material drops options the new one doesn't allow; untouched unlisted values save unchanged

**Checkpoint**: the card matches `mockups/card.html`.

## Phase 7: User Story 4 - Say it while adding a spool (P3)

**Goal**: the add step offers the same choices.

**Independent test**: add another brand's filament with three colors and glitter and find it drawn that way.

- [x] T032 [US4] In `web/src/filament/AddSpool.svelte`: brand and material selects as on the card, and `LookFields` in the describe step, filled in from the filament's saved look; send `look` with `hex` as the given colors
- [x] T033 [US4] In `web/src/filament/AddSpool.svelte`: draw the Bambu color step and the preview with each filament's look

## Phase 8: Polish

- [x] T034 [P] Describe looks, `shipped.ts` and the card in `PRINTSHOP.md`
- [x] T035 [P] Check the demo's setup and tour still work and use only made-up data in `web/src/demo/`
- [ ] T036 Run the server tests, `npm run format`, `npm run check`, `npm test`, then every row of `specs/014-filament-looks/quickstart.md` on the dev demo, as owner and guest, at desktop and phone widths, in Safari and Chromium
- [x] T037 Measure the card's alignment in the browser and compare it with the mockup
- [x] T038 Show the owner before and after pictures and have the shipped glitter and speck colors checked against real rolls; after approval, commit in `next`, then merge and push `dev` as `PRINTSHOP.md` says

## Dependencies & Execution Order

- Setup → Foundational → stories. Polish last.
- US1 first: it creates `LookFields.svelte`, which US2 and US4 extend.
- US2 needs US1. US3 and US5 need only Foundational and US1's changes to `SpoolCard.svelte` (same file, so one at a time).
- US4 needs US1, US2 and US5.

## Parallel Examples

- Foundational: T003, T006, T007 and T012 touch different files.
- US1: T013 alongside any server work. US3: T023 with T024. US5: T028 with T030.

## Implementation Strategy

**MVP**: phases 1 to 3. That alone fixes the complaint: every color shown and editable, with color shifts half and half.
Then glitter (US2), shared looks and reset (US3), lists (US5), the add step (US4). The owner tries the whole on the dev
demo before it lands.

## Phase 9: Convergence

- [ ] T039 Have the owner compare the glitter and speck colors in `web/src/filament/shipped.ts` with real rolls before a release, and correct any that differ, per SC-004 (partial)
- [x] T040 Draw a project's filament with the matched filament's look in `web/src/projects/FilamentList.svelte`, which now shows the file's one color with white glitter and no specks, per FR-005 (partial)
- [x] T041 Give the swatches in `web/src/filament/ColorList.svelte` each filament's saved look, as the add step's color list does, per FR-005 (partial)
