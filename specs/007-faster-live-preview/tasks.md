---
description: "Tasks for the faster preview of the running print"
---

# Tasks: Faster Preview of the Running Print

**Input**: the documents in `specs/007-faster-live-preview/`

**Tests**: included, because the constitution requires them for a change in page logic. Made-up data only.

**Where to work**: the dev worktree (`.claude/worktrees/dev`), on `next`. The change is tried on the dev demo
(`./dev-site.sh`) and approved by the owner before it lands on `dev`.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: different files and no unfinished dependency, so it can be done alongside others
- **[Story]**: the user story in [spec.md](./spec.md)

## Phase 1: Setup

- [X] T001 Run `npm run check` and `npm test` in `web/` to record a passing start

## Phase 2: Foundational

**Goal**: the wait can be read off on any device.

- [X] T002 Say how long the part took to be fully visible in the scene bar, `web/src/demo/Scenes.svelte` (plan.md, Design 5)
- [X] T003 Keep a build of the demo with only T002 in it, to compare with

## Phase 3: User Story 1 - The part is there when the desk is (P1)

**Goal**: no added wait, and a short fade.

**Independent test**: time a model the browser has kept, from opening the page to fully visible: SC-001 and SC-002.

- [X] T004 [US1] Add `onshown` to `ViewOptions` in `web/src/viewer/view.ts`, called once, after the first frame is submitted
- [X] T005 [US1] Go by `onshown` in `web/src/printer/LivePrint.svelte`, and drop its timer and `onsettled`
- [X] T006 [P] [US1] Shorten the fades to 0.3 s in `web/src/styles/view-3d.css` (the canvas and the light) and `web/src/styles/equipment.css` (`.live3b`)

## Phase 4: User Story 2 - The first look is quick too (P2)

**Goal**: the file and WebGPU load side by side.

**Independent test**: time a new file at 100 Mbps, and new shaders: SC-003 and SC-004.

- [X] T007 [US2] Test in `web/src/viewer/models.test.ts`: reading starts before WebGPU is ready, a failure of either is reported, and a loaded model isn't fetched again. See the first one fail
- [X] T008 [US2] Start both together in `loadModel`, `web/src/viewer/models.ts`

## Phase 5: Polish

- [X] T009 Time SC-001 to SC-004 with the rig, at least 5 loads each, one at a time, and record them in `specs/007-faster-live-preview/research.md`
- [X] T010 Compare the final picture before and after (SC-005), and when the printer panel shows (SC-006)
- [X] T011 [P] Describe it under "3D view" in `PRINTSHOP.md`
- [X] T012 Run `npm run check` and `npm test` in `web/`, then `./dev-site.sh`, and look at the desk and the Equipment tab
- [X] T013 The owner tries it in Safari on the dev demo, before and after, the shadow in particular (`specs/007-faster-live-preview/quickstart.md`). If the shadow is noticeable: several samples in the first frame in `web/src/viewer/view.ts`, then T009 again

## Dependencies

T002 and T003 come before everything after them. The two stories don't depend on each other. T009 to T013 need both.

**Parallel**: T006 alongside T004 and T005; T007 and T008 alongside User Story 1; T011 alongside T009.

**Smallest useful version**: User Story 1 alone, which saves about 0.8 s on every load.
