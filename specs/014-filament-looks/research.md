# Research: Filament Looks

## 1. Where a look is kept

- **Decision**: `looks` in `data/library.json`, one entry per filament, keyed as `kind_of()` in `library.py` already keys
  spools: brand, material, and color name (or the given colors when unnamed), lowercased.
- **Rationale**: A look belongs to a filament, outlives its spools and must reach spools added later (FR-006, FR-007).
  An unknown field is kept by older versions, and nothing needs converting.
- **Rejected**: A copy on every spool (drifts, and new spools need copying from a sibling). A file of its own (another
  thing to back up).

## 2. Given colors and drawn colors

- **Decision**: A spool's `hex` and `clear` stay what the printer, Bambu, the order or the add form gave. A look never
  overwrites them. The page lays the look over them.
- **Rationale**: Twin matching, slot memory and the cloud's "follow unless changed here" all compare `hex` (FR-010).
- **Exception**: Reset writes Bambu's listed colors back into `hex` (FR-009), which repairs what today's picker replaced.

## 3. Where a look is applied

- **Decision**: In one place in the page: a function that dresses the server's state (spools, slots, usage lines, a
  project's "have") with each filament's look and shipped traits before anything reads it. The server applies it only
  where it compares colors itself, in `find_stock` (FR-017).
- **Rationale**: About twenty components read `hex`. Changing the data once beats changing each of them, and the demo,
  which has its own server, gets the same drawing.
- **Rejected**: Resolving on the server (the demo server would have to repeat the shipped tables).

## 4. Shipped traits

- **Decision**: A small table in the page, `filament/shipped.ts`: glitter colors for Bambu's Galaxy and Sparkle, speck
  colors for Marble. Side by side comes from the catalog's color code (`T`), metallic and fiber from the material's name.
- **Rationale**: Only drawing needs them. `catalog.json` stays as taken from Bambu Studio.

## 5. Drawing

- **Gradient or side by side**: CSS `linear-gradient` as now, or `conic-gradient` with hard stops. SVG drawings (AMS,
  stand) get doubled stops from one helper.
- **Flecks**: tiles painted on a canvas, as `desk/textures.ts` does, one per kind and color set, kept once painted.
  Glitter: round, bright. Metallic: many tiny ones. Specks: irregular grains in three sizes, dull. Flecks keep apart, so
  none clump, and show at the same size on the shelf and in the AMS.
- **3D model preview**: takes the look's colors, and blends them as it does now. It draws a print, not a spool, so split,
  glitter and specks stay out of it.

## 6. Choosing

- **Brand and material**: the browser's own `<select>`, with Other or Not listed showing a text field below.
- **Bambu color**: a button showing swatch and name that opens a list of radio buttons. A `<select>` can't show swatches
  in every browser printshop supports, and no package is needed.
- **Color shades**: `<input type="color">` per color, as today. Reordering is by dragging, and by keyboard with the arrow
  keys on a focused color.

## 7. Strictness

- **Decision**: The card limits what can be chosen for Bambu. The server only checks that a look is well formed.
- **Rationale**: One owner, one client. Server rules would repeat the material table and could refuse a new release.
