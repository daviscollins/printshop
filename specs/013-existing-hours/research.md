# Research: Hours Already on the Printer

Read in the code on `dev` at `081748a`, and on Bambu's wiki, on 2026-12-29.

## Whether the printer says its total

- **Decision**: ask the owner. Nothing is read.
- **Found**: the report has no total that anyone has identified. Its `care` counters, which printshop already keeps, were
  compared with the hours printed between two of them: one didn't change and the other went down, by an amount that doesn't match
  those hours. The [Home Assistant integration](https://github.com/greghesp/ha-bambulab) follows the same reports and asks its
  users for the starting hours too. Its documentation says the number drifts and has to be adjusted now and then.
- **Alternatives**: adding up the hours of an H3C's or P3C's tools gives something else, since tools are replaced and lent.
  Reading files on the printer isn't allowed (constitution, II).

## Where each model shows it

- **Decision**: one more line, `hours`, in each model's `help` in `models.ts`.

| Model | On the printer's screen | Source |
|---|---|---|
| P2S | Settings, then Device and Serial Number | [guide](https://wiki.bambulab.com/en/p2s/manual/screen-operation) |
| X2D | the same | [guide](https://wiki.bambulab.com/en/x2d/manual/screen-operation) |
| H3C | the same | [guide](https://wiki.bambulab.com/en/h3c/manual/screen-operation-guide) |
| P3C | the same | [guide](https://wiki.bambulab.com/en/p3c/manual/screen-operation-guide) |
| P1S | Settings, then Device | [guide](https://wiki.bambulab.com/en/p1/manual/screen-operation) |
| A1, A1 mini | Settings, then Device, at Printing Time | [guide](https://wiki.bambulab.com/en/a1/screen-operation), for the A1 series |

- The guides call it usage time or printing time. The P1 series has it since firmware 01.05
  ([notes](https://wiki.bambulab.com/en/p1/manual/p1p-firmware-release-history)).
- **Not checked**: the screens themselves. The owner's P2S can confirm one of them, by looking.

## What the printer's total counts

- **Found**: the release notes of the P1 series and A1 mini say that abnormal pauses were added to it. printshop counts from the
  start of a print to its end, pauses included, so the two should stay close.
- **Not known**: whether a print that's still running is in the total. If it is, the printing done so far is in the reading; if
  not, at most that part of one print is missing. printshop adds only what's printed after the reading, in both cases.

## Saving a total with its date, not a difference

- **Decision**: save the hours and the moment. Hours printed is the reading plus `Usage.seconds_since(moment)`.
- **Rationale**: `seconds_since` already cuts off what was printed before a moment, for ended prints and the running one. Older
  prints that arrive later fall before it and add nothing, so nothing ever has to be corrected (FR-009).
- **Alternatives**: the difference, as the issue suggests, has to be worked out again whenever the account brings in older prints,
  and printshop couldn't tell those from new ones without the date.

## Where it's kept, and whose it is

- **Decision**: a list `readings` at the top of `data/care.json`. Each has the printer's id and model, and its serial number once
  that's known. See [data-model.md](./data-model.md).
- **Rationale**: a printer's id in printshop isn't one machine: its connection can be changed to another of the same model. The
  serial number is what the account's prints already go by. Matching when it's read means that nothing has to be moved
  when a model is corrected or a printer is replaced, deleted or added again.
- **Older versions** keep fields of `care.json` they don't know, so going back loses nothing.
- **Alternatives**: a field beside each printer's `done` would need moving in `use()`, `correct_model()` and for each way of
  removing a printer, and a replacement of the same model would inherit it. `printer.json` holds access codes and is
  written by every follower, so it's no place for this.

## A number typed by hand

- **Decision**: the page sends the text as typed, and the server reads it. Spaces, an apostrophe between thousands, and "h" or
  "hours" at the end are dropped. With both a comma and a point, the last one is the decimal. With one of them, up to two digits
  after it are decimals. Three digits after it could be either, so that's refused with a request to leave the separator out.
- **Rationale**: a field of type `number` handles a comma differently in each browser and can turn what was typed into nothing,
  which here would mean "clear it".
- **Alternatives**: reading "1,234" as 1234 would nearly always be right, but the spec asks to refuse what's ambiguous.

## Whether past prints are still on their way

- **Decision**: `cloud.reading` in `/api/state`: true from signing in, or asking for a sync, until the attempt to read the history
  is over, whether or not it worked.
- **Rationale**: `cloud.status` becomes `ok` before the history is read, so the step in setup would show 0 hours as if that were all.
  The page already loads the state every few seconds, so the number fills in by itself.

## When setup asks

- **Decision**: after the account step, if the wizard was opened to add a printer and that printer has no reading. Skipping any
  earlier step leads there too, but closing the wizard doesn't.
- **Alternatives**: before the account step, the number of hours found wouldn't be known. For every change of a connection, it would
  be asked again and again.
