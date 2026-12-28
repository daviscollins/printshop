# Implementation Plan: Faster Preview of the Running Print

**Branch**: `007-faster-live-preview` (worked on in `next`) | **Date**: 2026-12-27 | **Spec**: [spec.md](./spec.md)

## Summary

Most of the delay is a set wait and a slow fade, not work. The preview will fade in as soon as its first picture is drawn, over
0.3 s, and the model will be fetched and read while WebGPU is being set up. A throwaway trial met all four time targets
([research.md](./research.md), section 3).

## Technical Context

**Language/Version**: TypeScript 7, Svelte 5, CSS

**Primary Dependencies**: none new

**Storage**: N/A. The browser's `models` cache is used as it is.

**Testing**: Vitest, `svelte-check`, a timing rig outside the repository, and the owner's eyes in Safari

**Target Platform**: browsers with WebGPU; the targets are for Safari on an Apple silicon Mac

**Project Type**: web page. The server isn't touched.

**Performance Goals**: SC-001 to SC-004: 0.6, 0.8, 1.0 and 1.2 s from opening the page to fully visible

**Constraints**: the finished picture stays the same; nothing is prepared while no print is running

**Scale/Scope**: about five source files, plus the demo's scene bar

## Constitution Check

*Checked before research and again after design: passes, no exceptions.*

| Principle | How |
|---|---|
| I. Files and history | Nothing is written. |
| II. Read-only toward the printer | Nothing is sent. |
| III. Closed by default | No new route or data. Guests still only get files the server lets through. The rig and its data stay out of the repository. |
| IV. Small | No dependency. One new option, one reordered function, two transition times. |
| V. Checked | A test for the loading order. Timed before and after, and looked at in Safari. |
| VI. Calm and faithful | Only `opacity` moves, and `prefs` still decides. The owner sees before and after on the dev demo, the shadow in particular. |

## Design

1. **`web/src/viewer/view.ts`**: `ViewOptions.onshown`, called once, after the first frame is submitted. `onsettled` stays.
2. **`web/src/printer/LivePrint.svelte`**: `ready` follows `onshown`. The 250 ms timer goes, and so does `onsettled` there.
3. **`web/src/viewer/models.ts`**: `loadModel` starts `gpu()` and the reading together with `Promise.all`, so if either fails
   the other's failure is handled too. A model that's already on the card isn't read again. Project cards use the same
   function and gain the same.
4. **`web/src/styles/view-3d.css`** and **`equipment.css`**: 0.3 s for `.live3 canvas`, `.live3b` and the light
   (`.live3::before`), so the light leaves as the part arrives.
5. **`web/src/demo/Scenes.svelte`**: "Part shown after 0.56 s", from the end of the fade. With no animations there is no fade
   to wait for, so it goes by the `in` class.
   The bar is mounted after the page, so it also has to cope with a part that's already there.
6. **`web/src/viewer/models.test.ts`** (new): reading starts before WebGPU is ready; a failure of either is reported once; a
   loaded model isn't fetched again.
7. **`PRINTSHOP.md`**, "3D view": when the preview appears, that the file and WebGPU load side by side, and why nothing is set
   up ahead without a print.

**Only if the owner notices the shadow**: several samples in the first frame (research, section 4), timed again.

**Order**: 1 to 4 are one change. 5 comes first, so the owner can see the old figure on their Mac before the new one.

## Project Structure

### Documentation (this feature)

```text
specs/007-faster-live-preview/
├── spec.md
├── plan.md
├── research.md
├── quickstart.md
├── checklists/requirements.md
└── tasks.md        # made by /speckit-tasks
```

No `data-model.md` or `contracts/`: no data and no interface to the outside changes.

### Source Code

```text
web/src/
├── printer/LivePrint.svelte
├── viewer/{view,models,models.test}.ts
├── styles/{view-3d,equipment}.css
└── demo/Scenes.svelte
PRINTSHOP.md
```

**Structure Decision**: the change stays inside the page's existing folders.
