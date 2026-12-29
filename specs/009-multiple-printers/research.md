# Research: Several Printers, a Desk for Each

What was found in the code on 2026-12-28, and what was decided. Shapes are in [data-model.md](./data-model.md).

## 1. How several printers are saved

**Decision**: `printer.json` stays the first printer's, with the fields it has now, and gains `id`, `name`,
`more` (the other printers) and `removed`. In the other files, whatever is already there keeps its meaning and
belongs to the first printer, and other printers' things go in new fields beside it.

**Why**: nothing has to be converted, so an update can't damage anything (principle I). An older version still
reads its own fields and keeps the ones it doesn't know, so going back works and this can be a MINOR release.

**Instead of**: a new `printers.json`, which leaves two files with an access code in them, or converts one and
breaks going back. Or a folder for each printer, which splits upkeep and slots from what they belong to.

**Cost**: the first printer's things are keyed plainly and the rest by printer. Only the module that owns each
file knows this.

## 2. A printer's id

**Decision**: the first printer's id is always `first`. Others get a random one. It isn't the serial number.

**Why**: guests get the id, and never a serial number. If the first is removed, no other takes over its id or its
plain fields. It moves to `removed` and gets both back if it's added again.

## 3. Following several at once

**Decision**: a `Printers` class in a new module, `printers.py`, owns `printer.json` and has one `Printer`
thread for each connected printer. A thread is given its own settings and reconnects only when those change.

**Why**: today `Printer` watches the time `printer.json` was changed. With one file, saving one printer would
drop the connection to all of them (FR-006, story 5).

The firewall needs no change: it already allows port 8883 at any home address.

## 4. Where a spool is

Three places go wrong with a second printer, and none would be noticed until weights or states were off:

- **`slots` and `slot_tray`** are keyed `0-1`, which every printer has. **Decision**: other printers' keys are
  `<printer>/0-1`.
- **`note_gone`** marks a finished spool as taken out when it's in none of the reported slots. Each printer
  would mark the other's, and the other's next report would reopen the spool. **Decision**: a spool remembers the
  printer that last reported it (`seen_in`), and only that one can say it's gone. Another printer reporting it
  also proves that it was moved.
- **A printer that's off** goes on showing its last slots. **Decision**: each printer notes when a tag appeared
  in a slot. If two claim a spool, the later appearance has it. A repeated report isn't an appearance.

Weights need no more: a tagged spool's comes from the tag's own reading, whichever printer sends it.

## 5. Untagged spools set in Bambu's app

`mount` is the slot Bambu's cloud gives, as AMS and slot, without a printer. With two printers it could be either.

**Decision**: with one printer, nothing changes. With more, `mount` only counts if the entry names a device that is
one of the printers. Whether Bambu sends one isn't known, so the names of the fields are logged once, never what's
in them, as `tell_fields` does for prints. Without it, the owner picks the spool by hand for that slot.

**Instead of**: guessing by material, which can take filament off the wrong spool.

## 6. The print log and the history

**Found**: `print_log.py` takes the last entry as the running print. With two printing, each would close the
other's as "unknown" at every report.

**Decision**: entries record `printer`, and "the running one" is the last unfinished entry of that printer. One
without `printer` belongs to the first printer set up of its `model`, which is what counts it today.

Bambu's history has each print's device (`serial` in `history.json`), so it already divides. Two changes:

- Joining the log with the history by start time (within 20 minutes) must not pair prints of different printers.
- An unconnected printer counts its model's prints only where no other printer has claimed the serial number.

## 7. Upkeep

**Decision**: `care.json` keeps its top level for the first printer, with the others' `done`, `since`, `model`,
`dryer`, `shelved` and counters under `printers`. The account's history stays shared.

## 8. What is on which printer

**Found**: `on` is yes or no. With a count of 2, it can't say "one on each". `position`, `connected`, `tools_seen`
and `models_used` all assume one printer too, and `in_rack` finds tools by model, so two P3Cs would mix.

**Decision**: `in_use`, `{printer: how many}`, beside `on`, which stays true when any printer uses it. An item
that is `on` without `in_use` is the first printer's. Rules such as "one plate at a time" then apply to one
printer, and the total can't pass `qty`: putting on the last one takes it off the other printer.

**Instead of**: splitting an item in two when its uses differ, which breaks "one item, one count".

## 9. Which board an accessory is on

**Decision**: worked out on the page by one function, in this order:

1. The models the owner set (`for_models`).
2. What is recorded: a hotend's group, a tool's printer, a plate's size, a spare's `fits`.
3. Bambu's products: the `models` and `needs` that "Add accessory" already goes by, found by name.
4. For an AMS, the models that take it. For a printer, its own model.
5. Otherwise it isn't known, and it's on every board.

One that fits none of the printers set up is on every board, with "For …". This is by model, so two P2S have the same
board except for what's in use.

**Why on the page**: the product list is there. The server needs only 1 and 2, for the spares a job counts.

A Silicone sock or another spare saved with one printer's `fits` stays on that printer's board only, though it may
fit more. The owner can add to it. Guessing would break SC-005.

## 10. What the page gets

**Decision**: `/api/state` sends `printers`, each with what is now `model`, `printer`, `care` and `found`. The store
picks the desk's and puts them where they are today, so `shop.data.printer` and the rest keep working in the 40 or
so places that read them. It does the same with each part's `on`.

**Why**: the top desk and the Equipment tab read the same object, so they can't show different printers (FR-007a).
All desks are already there, so switching doesn't wait for the server.

**Instead of**: asking the server for one desk, which adds a wait and hides the others' progress.

## 11. The switcher

**Decision**: the tray from `mockups/desks.js`, under the header on both desks. It's a `tablist` like the tabs, with
arrow keys. Each has the printer's name and one word or number. On a phone these are under each other, and with more
than four printers the tray scrolls inside itself.

| Shows | When |
| --- | --- |
| `34%` | Printing |
| `Paused` | Paused, so also when filament ran out |
| `Finished`, `Stopped` | For 12 hours after a print, or until the next |
| `Ready` | Connected, nothing to say |
| `Offline` | Connecting, not reachable, an error, or never connected |

A failed print and one the owner stopped are reported alike (`FAILED`), so both are "Stopped", as in the print
history. `aria-label` has the full words.

**Movement**: the printer's things slide off the mat to one side and the next ones come from the other, about half
a second in all. The mat, lamp, tools and cats stay. On the Equipment tab its desk slides the same way at the same
time, and the board changes in place. With "Reduce motion" it's an instant change. Between a standard and a minimal
desk nothing slides, because the whole top is replaced.

## 12. The rest of the page

- `livePrint()` and `printing()` take the first running print they find. They have to take the desk's printer's.
- The browser tab follows the desk in front, then any other that's printing.
- `/api/projects` builds the whole state to learn which spools are loaded. It gets its own smaller call, or it
  would do that for every printer.
- Cards and labels that say "on the printer" name it when there are several.

## Not known

- Whether Bambu's filament entries name the device (5). Only the owner's log can say. Nothing waits for it.
- How two real printers behave together. The tests use made-up reports.
