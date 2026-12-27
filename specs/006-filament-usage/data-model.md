# Data Model

Every new field is optional, so existing files load unchanged and an older version ignores them.

## Spool (`library.json`, `spools[]`)

| Field | Meaning |
|---|---|
| `finished` | date finished, `""` if not or not known |
| `empty` | `""`, or the date it was seen to run out; cleared when the owner answers |
| `gone` | finished, and since seen in no slot |

**Reads empty** (the page asks): `state` is `open`, the spool isn't in the running print (`in_print`: it feeds it now or has fed it), and `left <= 0` or `empty`.

| From | To | When |
|---|---|---|
| open or sealed | finished | the owner says so (the question, the card, or Status) |
| reads empty | open, with a weight above 0 | the owner says some is left (hand entry, so syncing keeps it) |
| finished | open | the owner reopens it, or a `gone` roll is put in a slot again and reads above 0 |

Finishing keeps `left` as it was; the remainder is not use. Syncing never sets `finished`.

## Hand entries (`library.json`, `used[]`)

`{spool, grams, at, line, color, hex}`, added by "Used some". Weighing and editing `left` are corrections, not use.
Material and color are copied so that deleting a spool changes no total.

## Print (`prints.json`)

| Field | Meaning |
|---|---|
| `fed` | spool ids seen feeding it |
| `rolls` | `{spool id: {line, color, hex}}` for those in `fed` or `used` |
| `edge` | spool ids that were on the edge while feeding it |
| `ran_out` | spool ids that ran out during it |
| `wins` | set on FINISH: `edge` minus `ran_out` |

`MOST_PRINTS` trimming is removed. A print in progress when printshop restarts keeps what it had noted.

## Account print (`history.json`)

Adds `split: [{grams, type, hex, filament, slot}]`, empty when Bambu sends none or it doesn't add up to the total.

## Settings (`settings.json`)

| Field | Default | Meaning |
|---|---|---|
| `edge_g` | 30 | a roll at or under this is on the edge (0 turns the sign off) |
| `hide_usage` | false | guests get no usage figures |

## Use line (worked out, not stored)

`{at, grams, line, color, hex, spool, print, name, project, failed, cost}`. Empty `line` means "Unknown".

Credit for one print, first that applies:

1. The account's split, each part matched to a spool in `fed` by material and color.
2. The log's measured drop per spool; any rest of the account's total goes to the one spool in `fed` not yet credited,
   or else to Unknown.
3. The account's total to the only spool in `fed`, or else to Unknown.

A part with no matching spool keeps the account's material and color, with no `spool`.
