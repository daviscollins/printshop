# Data Model: Several Printers, a Desk for Each

Everything is added beside what's there. A file from before stays valid and is about the first printer. Why is in
[research.md](./research.md).

## Printer — `data/printer.json` (secret)

| Field | Now | With several |
| --- | --- | --- |
| `model`, `ams`, `ip`, `serial`, `code`, `pin` | the printer's | the first printer's, unchanged |
| `id` | | `first`, also when missing |
| `name` | | what the owner calls it. Missing means the model's name |
| `more` | | list of the others, each with all the fields above |
| `removed` | | list of `id`, `name`, `model`, `ams`, `serial`. Never `code` or `pin` |
| `known` | | on one that was added back and not connected yet: the serial it had |

If the first printer is removed, its fields go and `more` stays. "No printer" is then no `model` and an empty `more`.

**Rules**
- `name`: 1 to 30 characters, and no two alike. A second P2S starts as "P2S 2".
- A `serial` is on one printer only. Adding it again is refused, with the name of the one that has it.
- Adding a printer whose serial is in `removed` gives it its old `id`. Without a serial, which
  setup asks for second, it's taken to be the last one of its model that was removed. If a connection then shows
  another serial, that one is put away again and the new printer gets an id of its own.
- A removed printer's prints count toward no other's hours.
- The order is that in which they were added.

**States**: added → connected ⇄ changed → removed → added again.

## Spool — `data/library.json`, `spools`

| New field | |
| --- | --- |
| `seen_in` | the printer that last reported it. For syncing, never sent to the page |

`slots` and `slot_tray`: keys are `0-1` for the first printer, `<printer>/0-1` for the others.
`connected`, `tools_seen`: the first printer's as now, the others' under `by_printer.<printer>`.

## Accessory — `data/library.json`, `parts`

| Field | Meaning |
| --- | --- |
| `on` | in use on any printer |
| `in_use` *(new)* | `{printer: how many}`. Missing with `on` means the first printer |
| `position` | the slot in the rack of the one printer in `in_use` |
| `was_on` | as now: the model it was taken off by a change of model |
| `was_with` *(new)* | `{printer: how many}`, set when that printer was removed |
| `for_models` *(new)* | the models the owner says it fits. Missing means printshop works it out |

**Rules**
- The sum of `in_use` never passes `qty`. Using the last one somewhere else takes it off where it was.
- Each printer has at most one plate, a hotend to each nozzle, and one tool to a position.
- A plate of the wrong size, or an AMS the printer can't take, is never in use on it.
- `in_use` is empty unless `state` is `here`.
- `for_models` counts in `identity`, so items that differ only in it stay apart.
- Editing at one desk changes only that printer's entry in `in_use`.

## Upkeep — `data/care.json`

Top level: the first printer's, as now. `printers`: `{printer: {model, done, since, dryer, shelved, printer}}` for
the others. A printer's starts when it's added. A removed one's stays.

## Print — `data/prints.json`

| New field | |
| --- | --- |
| `printer` | the id. Missing means the first one set up of the print's `model` |

One print can be running for each printer. `data/history.json` is unchanged and tells printers apart by `serial`.

## In the browser

`deskAt`: the id of the desk last used on this device. If that printer is gone, the first in the list.
