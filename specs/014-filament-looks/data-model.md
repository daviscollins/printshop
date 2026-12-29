# Data Model: Filament Looks

## `library.json`: `looks`

`{ "<filament key>": Look }`. Absent means no looks. An entry exists only once the owner saved a changed look.

**Filament key**: `brand|line|color` lowercased, where `color` is the color name, or the given `hex` joined by commas
when there's no name. Same formula in `library.kind_of` and the page's `kindOf`.

## Look

| Field | Type | Rule |
|---|---|---|
| `hex` | list of `#RRGGBB` | 1 to 8, in drawing order |
| `split` | bool | side by side; meaningful with 2 or more colors |
| `finish` | `regular`, `silk`, `matte`, `metallic`, `glow` | |
| `glitter` | list of `#RRGGBB` | 0 to 4 |
| `specks` | list of `#RRGGBB` | 0 to 4 |
| `shimmer` | `#RRGGBB` | used when metallic |
| `clear` | bool | see-through |
| `fiber` | bool | fiber flecks |

A missing field falls back to the shipped one.

## Drawn look, in order

1. The saved look's field, if present.
2. Else what's shipped: `split` from the catalog code, `glitter` and `specks` from `shipped.ts`, `finish` and `fiber`
   from the material's name, `hex` and `clear` from the spool.
3. A Galaxy or Sparkle material with an empty `glitter` is drawn with white glitter (FR-012).

## Spool

No new fields are stored. `/api/state` adds `look` to a spool whose filament has one.

## Changes

| Action | Effect |
|---|---|
| Save a card with a changed look | `looks[key]` = the look. Every spool of the key shows it. |
| Save a card without touching the look | `looks` unchanged. |
| Rename brand, material or color | The spool takes the new key's look. The old entry stays. |
| Reset | `looks[key]` removed. For a listed Bambu filament, `hex` and `clear` of every spool of the key become the list's. |
| Delete or finish a spool | The entry stays. |
| Sync with printer or cloud | `looks` unchanged. |

A spool entered as Not listed follows the listed rules once the catalog has the same material and color name. Its saved
look keeps applying until reset.
