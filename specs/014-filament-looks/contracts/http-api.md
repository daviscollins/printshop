# HTTP API: what changes

## `POST /api/spool` (owner only, as now)

Two optional fields:

- `look`: a Look ([data-model.md](../data-model.md#look)). Saved for the filament the spool is once the edit is applied.
  Left out when the card's look wasn't touched.
- `reset`: `true` removes that filament's look. With `hex` (and `clear`), those are written to every spool of the
  filament. `look` and `reset` together are refused.

A look that isn't well formed is refused with a message, and nothing is saved. Unknown keys in it are dropped. `hex` in
the body stays the spool's given colors: the card sends it only when a catalog color or the material changes it.

## `GET /api/state`

- `looks`: the whole map, for adding spools and for a card whose filament is being changed. Removed for guests.
- `spools[].look`: present when the spool's filament has one. Guests get it too.

## `GET /api/projects`

`filaments[].have` is found by the look's first color, and its `hex` is the look's.
