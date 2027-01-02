---
description: "Tasks for shelf layouts"
---

# Tasks: Shelf Layouts

**Input**: [spec.md](./spec.md), [plan.md](./plan.md)

**Where to work**: the `dev` worktree, on `next`. `npm run check` and `npm test` in `web/` pass before each commit.

## Arrangements (stories 1 to 3)

- [X] T001 Test and write the rows for all three arrangements in `web/src/filament/layout.ts`
- [X] T002 [US1] Add Best fit and Sort by material to the orders in `web/src/filament/spools.ts`, Best fit as the start
- [X] T003 [US1] Split `Shelf.svelte` into `Item.svelte` and `Wall.svelte`, and style rows and boards in `web/src/styles/`
- [X] T004 [US3] Name each spool's material on the long shelf

## On the way (story 5)

- [X] T005 [US5] Test and change the filters in `web/src/filament/spools.ts` and `Filament.svelte`

## Counter (story 4)

- [X] T006 [US4] Move the counter beside the tabs in `web/src/styles/usage.css`

## Finish

- [X] T007 Update `PRINTSHOP.md`
- [X] T008 Measure SC-001, SC-002, SC-005 on the demo at 390, 768 and 1200 px, lamp on and off, and as a guest would see it
- [X] T009 Before and after pictures, approved, then `dev`
