# Implementation Plan: Sealed Refills

**Branch**: `018-sealed-refills` (made on `next` in the dev worktree) | **Date**: 2027-01-01 | **Spec**: [spec.md](./spec.md)

## Summary

A spool's `refill` mark, which imported orders already save, becomes a field that the owner can set. The page shows it
while the spool is unopened: in the words on the shelf, in search, and as a choice on the spool's card and in Add spool.
Loading a refill already opens it in every case but one, which the server gains.

## Technical Context

**Language/Version**: Rust (server), TypeScript and Svelte 5 (page)
**Primary Dependencies**: none new
**Storage**: `refill` on a spool in `library.json`, true or false, as orders save it today. Nothing is migrated
**Testing**: `server/check.sh`, `compare/visitors.py`, `npm run check` and `npm test` in `web/`, then the dev demo
**Constraints**: nothing new is sent to Bambu or the printer

## Constitution Check

| Principle | How this stands |
|---|---|
| I. Nothing lost | Pass. Fields are only added to. Old notes that say "Refill." stay. An earlier version keeps the mark as an unknown field |
| II. Read-only | Pass. The mark is never sent |
| III. Closed by default | Pass. Guests already get `refill` with a spool, and can't post changes |
| IV. Small | Pass. No packages, no new routes |
| V. Checked | Pass. Tests for opening, saving, merging and search; looked at on the dev demo |
| VI. Calm, aligned, faithful | Pass once the before and after pictures are approved. A drawing of a refill has to be true to a real one |

No departures and no new interfaces. Research, data model and quickstart documents were left out: there is one existing
field, and the spec's acceptance scenarios are the checks.

## Source Code

```text
server/rules/src/
├── spools.rs            # refill: bool, a field the server knows
├── spools/edit.rs       # takes refill from the page
├── spools/cloud.rs      # opens a refill reported in a printer; a merge keeps the mark
└── orders/import.rs     # no more "Refill." in the notes
server/rules/tests/recorded/orders.json, spools.json   # the notes they expect
web/src/
├── types.ts             # refill on Spool
├── filament/spools.ts   # isRefill: refill, unopened and not loaded (tested)
├── filament/filters.ts  # search finds "refill" (tested)
├── filament/Item.svelte        # the words
├── filament/SpoolCard.svelte   # the choice, and the status it changes
├── filament/AddSpool.svelte    # the choice for Sealed and On the way
└── demo/data.ts, server.ts     # made-up refills; saving the choice
PRINTSHOP.md
```

## Decisions

- **One rule for showing it**: `refill`, and the status is Sealed or On the way, and it's in no slot. Everything that
  names a refill asks that, so an open, loaded or finished spool can't be called one (FR-002).
- **Opening never clears the mark.** Only choosing On a spool does (FR-013). So a refill set back to Sealed is a refill
  again with no extra record.
- **Loading** already opens a spool when its tag is read or it's picked for a slot. The one gap is Bambu's library
  reporting a sealed refill as in a printer; that now opens it, for refills only.
- **The card changes the status itself.** Choosing On a spool on a Sealed one sets the status to Open and fills in today
  before saving, and choosing Refill again puts both back. The server stores what it's sent.
- **Opened date** (FR-014): setting any spool to Sealed on its card empties the date there, before saving.
- **A merge** of two entries keeps the mark if either had it.

## The look on the shelf

Words only: a refill is drawn in the same box as a spool. The line under it says "Sealed • Refill", or "On the way • Refill",
with a bullet and a capital R. Chosen from seven pictured looks.
