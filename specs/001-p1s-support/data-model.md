# Data Model

All files are in `data/`. Fields not listed are unchanged, and unknown fields are kept.

## printer.json (mode 0600)

| Field | Meaning | Rule |
|---|---|---|
| `model` | `"P2S"` or `"P1S"` | required once the file exists |
| `ams` | the AMS picked in setup | optional |
| `ip`, `serial`, `code`, `pin` | the connection | all present or all absent |

No file: no model chosen. Model only: saved, not connected. A model change drops a connection
whose serial belongs to another model.

**Migration** (at start, before anything else writes): a file with a connection and no `model`
gets the model of its serial, else `P2S`. With no file but an existing library with spools or
parts, or a `care.json`, write `{"model": "P2S"}`. A new install gets nothing.

## care.json

| Field | Meaning |
|---|---|
| `model` | whose `done` and `since` these are; missing means P2S |
| `done`, `since` | as today |
| `shelved` | `{model: {done, since}}` for other models used before |

On a change: put the current pair under `shelved[old]`, take `shelved[new]` or start empty.

## library.json, `parts`

| Field | On | Meaning |
|---|---|---|
| `fits` | nozzle | model the hotend fits; empty means P2S. Part of what makes two parts the same |
| `was_on` | printer, plate, nozzle | model it was taken off by a model change; cleared when put on again |

`models_used` (beside `parts`): the models that have had their stock parts, so one since removed
stays off.

On a change from A to B:
1. Printer, plate and nozzle that are on: `on = false`, `was_on = A`. AMS units are untouched.
2. Parts with `was_on = B`, still here with a quantity: `on = true`, `was_on` cleared.
3. A printer of B is added if none is kept.
4. The first time B is used (it isn't in `models_used`), add B's stock plate and hotend if none is
   on. Parts already on stay.

A printer entry whose name gives no model is taken off like the other model's. A first pick does
steps 3 and 4. Migration does neither.

## prints (log)

`model`: the model that printed it. Missing means P2S.

## bambu.json (mode 0600)

Unchanged: `token`, `saved`. The email address and code are not stored.
