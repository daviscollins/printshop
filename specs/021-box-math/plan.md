# Implementation Plan: Sums in Number Boxes

**Branch**: `021-box-math` (made on `next` in the dev worktree) | **Date**: 2027-01-01 | **Spec**: [spec.md](./spec.md)

## Summary

An attachment, `sums`, on each number box. The box stays the browser's own until a sign is typed, holds the sum as text for
that long, and is a number box with the result again once it's left.

## Technical Context

TypeScript and Svelte 5, page only. No packages, no saved data, nothing on the server.

## Constitution Check

Pass. No departures, no data model and no new interfaces.

## Source Code

```text
web/src/lib/
├── sums.ts      # new: what a sum comes to (tested)
└── sum-box.ts   # new: the attachment
```

It's on the 22 boxes of FR-001, in `SpoolCard`, `AddSpool`, `FinishRoll`, `Filament`, `PartEditor`, `AddPart`, `Settings` and
`Wizard`.

## Decisions

- **The box changes type only during a sum.** A browser's number box can't hold `820-45`, and making it a text box for good
  would lose its arrows, limits, messages and phone keyboard. This way a plain number never meets the new code.
- **The result goes in as if it was typed**, with the same events, so the cards and Settings needed no changes of their own.
- **The box's own limits judge the result.** One it refuses stays as typed and marked, and nothing is told of a change.
- **Not on touch screens**, going by `pointer: coarse`.
