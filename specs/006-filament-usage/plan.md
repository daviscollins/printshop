# Implementation Plan: Filament Usage and Finished Rolls

**Branch**: `006-filament-usage` (built on `next` in the dev worktree, lands on `dev`) | **Date**: 2026-12-27 | **Spec**: [spec.md](./spec.md)

## Summary

Three things on one foundation, knowing which roll is feeding a print: a playful sign on a roll that's nearly gone,
asking before a roll is marked finished, and a usage section on the Filament tab. Figures are worked out from what
printshop already stores, with no new data file. See [research.md](./research.md).

## Technical Context

**Language/Version**: Python (the image's), TypeScript and Svelte 5

**Primary Dependencies**: standard library, `cryptography`; no new ones

**Storage**: JSON files in `data/`

**Testing**: `unittest` in the `printshop:local` image; `vitest` and `svelte-check` in `web/`

**Target Platform**: OrbStack containers on macOS; current browsers

**Project Type**: web app with a small server

**Performance Goals**: the usage section appears at once with a few thousand prints

**Constraints**: read-only toward the printer and Bambu; four report and account details are unverified (research 1-4),
and each has to degrade to "unknown"

**Scale/Scope**: one owner, one printer

## Constitution Check

| Principle | How the design meets it | Result |
|---|---|---|
| I. Nothing lost | Optional fields only; print log no longer trimmed; hand weights still win; deleting a spool keeps totals | Pass |
| II. Read-only | Same requests to printer and Bambu; one extra sync when a print starts, never more than one a minute | Pass |
| III. Closed by default | New GET filters for guests and refuses when hidden; POSTs sit behind the owner check | Pass |
| IV. Small | No package or new file; charts are CSS; any AMS mix | Pass |
| V. Checked | Server and page tests; unverified details are listed and degrade safely | Pass |
| VI. Interface | Sign, question and section are shown before and after, and approved; motion follows `prefs` | Pass |

Rechecked after design: no violations.

## Project Structure

### Documentation (this feature)

```text
specs/006-filament-usage/
├── spec.md, plan.md, research.md, data-model.md, quickstart.md
├── contracts/usage-api.md
└── tasks.md    (made by /speckit-tasks)
```

### Source Code

```text
app/printshop/   usage.py (new: use lines), library.py, spool_sync.py, print_log.py, printer.py,
                 maintenance.py, bambu.py, settings.py, state.py, projects.py, web.py
web/src/         filament/ (Shelf, SpoolCard, Filament, Usage.svelte and usage.ts new), printer/ (Ams, AmsLite,
                 LivePrint or PrinterPanel), shell/Settings, types.ts, demo/, styles/
tests/           test_usage (new), test_library, test_spool_sync, test_printer, test_settings, test_web
PRINTSHOP.md, IDEAS.md
```

**Structure Decision**: the existing layout, plus one server module and one page component.

## Order of work

The roll running out now won't wait, so each step is usable by itself.

1. **Finishing** (Story 2): fields, finish and reopen, the question, what's left or coming. A spool already at
   0 g is asked about as soon as this lands.
2. **Filament chicken** (Story 1): which spool feeds, the setting, the sign, the tally.
3. **Usage** (Story 3): use lines, `/api/usage`, the section, hiding from guests.
4. **Looking back** (Story 4): a finished roll's prints and what was not recorded.

For steps 1 to 3, a picture of the proposed look comes before the page code.

## Risks

- If Bambu sends no split, account-only prints are "Unknown" by material and color. The log still covers new prints.
- If a run-out doesn't read as an empty slot, a lost gamble could count as won. Check on the first real run-out.
- Reading the whole history again after the parser changes is the one burst toward Bambu; it backs off as today.

## Complexity Tracking

None.
