# Implementation Plan: Filament Colors and Glitter on the Spool Card

**Branch**: `014-filament-looks` (worked on in the `next` worktree) | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

## Summary

A filament's look is saved once, in `library.json`, and laid over its spools. The colors the printer, Bambu and orders
gave stay untouched, so recognition works as before. The page applies looks and the shipped glitter and specks in one
place, the drawing learns side by side, colored glitter, specks and metallic, and the spool card becomes lists and color
squares as in the mockup. See [research.md](./research.md).

## Technical Context

**Language/Version**: Python 3 (standard library), TypeScript, Svelte 5, CSS

**Primary Dependencies**: none new

**Storage**: a new map, `looks`, in `data/library.json`. Nothing is converted.

**Testing**: `unittest` for the server, Vitest and `svelte-check` for the page, pictures on the demo

**Target Platform**: the printshop container; Safari first, then Chromium and Firefox

**Project Type**: web service and its page

**Performance Goals**: fleck tiles are painted once per color set, not per spool; the shelf scrolls as it does now

**Constraints**: nothing new is sent to the printer or Bambu; a single-color spool that isn't Marble or Metal looks as
today; page and server go out together

**Scale/Scope**: about four server files, fifteen page files, the demo and the manual

## Constitution Check

*Checked before research and again after design: passes, without exceptions.*

| Principle | How |
|---|---|
| I. Files and history | Only a map is added. A look never overwrites a spool's colors; reset, which does, is the owner's click and the daily backup covers it. |
| II. Read-only toward the printer | Nothing is sent. |
| III. Closed by default | No new route. Guests don't get the `looks` map, only the look of spools they already see. |
| IV. Small | No dependency. Native controls, plus one swatch list built from radio buttons. |
| V. Checked | Server and page tests below; looked at on the demo. |
| VI. Calm and faithful | Existing card styles and spool drawing. Before and after pictures are approved before it lands. Shipped glitter and specks are checked against real rolls by the owner. |

## Design

### 1. Saving and sending (US1, US3): `library.py`, `state.py`, `project_view.py`

- `kind_of` trims what it keys on. `clean_look()` checks a look. `edit()` handles `look` and `reset`.
- `view_spool` adds `look`; `state()` adds `looks`; `guest_state` removes `looks`.
- `find_stock` compares and returns the look's colors where a spool has one.
- Spools from orders, the printer and the cloud need nothing: they match by key.

### 2. Dressing the data (US1-US3): `filament/looks.ts` (new), `filament/shipped.ts` (new), `store.svelte.ts`

- `kindOf`, `lookOf(filament, saved, catalog)` and `dress(state, catalog)`, by
  [data-model.md](./data-model.md#drawn-look-in-order). Dressed spools keep the server's colors as `given`.
- Slots with a spool take its look; others take their filament's. Usage lines and project "have" are dressed too.
- `types.ts`: the new fields, and `code` on `CatalogColor`.

### 3. Drawing (US2): `paint.ts`, `SpoolArt.svelte`, `desk/textures.ts`, `shelves.css`

- `paint()` takes split, finish, glitter, specks, shimmer and fiber; one `fill()` serves swatches and usage bars, one
  `stops()` the SVG drawings (`Ams`, `AmsArt`, `TowerArt`, `LiteStand`, `BoxArt`, `MinimalSlot`).
- Fleck tiles are passed to the spool as a style, replacing the single `--glitter` layer.

### 4. The card (US1, US5): `SpoolCard.svelte`, `LookFields.svelte` (new), `ColorList.svelte` (new), `materials.ts`

- As [contracts/spool-card.md](./contracts/spool-card.md). `LookFields` holds blend, finish and color squares;
  `ColorList` is the Bambu swatch list. `save()` sends `look` only when touched, and `hex` only when the catalog color or
  material changed it.

### 5. Adding (US4): `AddSpool.svelte`

- The describe step uses the same brand and material selects and `LookFields`, prefilled with the filament's look.

### 6. Demo and manual

- `demo/server.ts` and `demo/data.ts`: `looks`, `look`, `reset`, and made-up spools covering gradient, side by side,
  glitter, specks and metallic (FR-016). `PRINTSHOP.md` describes looks.

## Order

1. Saving and dressing, with tests.
2. Drawing: US2 is visible from here on.
3. The card (US1, US3, US5), then adding (US4).

## Tests

- `test_library.py`: saving, cleaning, reset, rename, keys with and without a color name.
- `test_spool_sync.py`: a look survives a sync and doesn't change matching.
- `test_projects.py`, `test_web.py`: `have` follows the look; guests get no `looks` map.
- Vitest: `lookOf` and `dress` for each shipped case, `paint`, and the demo server.

## Project Structure

```text
app/printshop/   library.py, state.py, project_view.py
web/src/         filament/ (looks, shipped, paint, SpoolCard, LookFields, ColorList, AddSpool, ...), printer/, equipment/, demo/
tests/           test_library.py, test_spool_sync.py, test_projects.py, test_web.py
```

## Complexity Tracking

Nothing to justify.
