# Implementation Plan: Shelf Layouts

**Branch**: `020-shelf-layouts` (made on `next` in the dev worktree) | **Date**: 2027-01-01 | **Spec**: [spec.md](./spec.md)

## Summary

The Filament tab lays its spools out in rows of equal spots. Two arrangements keep a shelf for each material, Best fit and
A to Z; the other three put every spool on one long shelf. On the way becomes a switch of its own, and the counter moves up
beside the tabs.

## Technical Context

**Language/Version**: TypeScript and Svelte 5
**Primary Dependencies**: none new
**Storage**: none new. The order is remembered on the device under `sort`, as before
**Testing**: `npm run check` and `npm test` in `web/`, then measured on the dev demo at phone, tablet and computer widths
**Constraints**: page only. The server and saved data don't change

## Constitution Check

| Principle | How this stands |
|---|---|
| I to III | Pass. Nothing is written or sent, and guests see what they saw before |
| IV. Small, built on the platform | Pass. CSS grid and subgrid; no packages |
| V. Checked before it's done | Pass. Tests for the arrangements and filters; looked at on the dev demo |
| VI. Calm, aligned, faithful | Pass once the before and after pictures are approved |

No departures, no data model and no new interfaces.

## Source Code

```text
web/src/filament/
├── layout.ts          # new: which spool stands in which spot (tested)
├── Wall.svelte        # new: the rows and their shelves
├── Item.svelte        # was Shelf.svelte: one spool and its caption
├── filters.ts         # new: what each button shows, and which others it releases (tested)
├── spools.ts          # the five orders
└── Filament.svelte
web/src/styles/shelves.css, usage.css, fold.css, projects.css
PRINTSHOP.md
```

## Decisions

- **Rows are worked out, not left to wrapping.** The page measures the wall, takes as many spots of 124 px as fit (3 at least)
  and places every shelf itself. Wrapping can't pick which shelf shares a row. It also replaces the spot widths that phones and
  folding phones had of their own.
- **Best fit** takes the first shelf left in the alphabet, fills the rest of its row with the shelves that add up closest to
  it, and goes on. It is used only where it beats A to Z in rows or in spots left empty, so the alphabet is kept when it costs
  nothing. Trying every order was left out: the rows it could save don't pay for it.
- **One board for each shelf**, drawn once, not a piece under each spool.
- **The counter** stays part of the Filament tab and is pulled up beside the tabs with a negative margin. Positioning it
  absolutely would make it jump while the tab eases in.
- **Look**: from [mockups](mockups/).
