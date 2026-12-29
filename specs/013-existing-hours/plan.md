# Implementation Plan: Hours Already on the Printer

**Branch**: `013-existing-hours` (worked on in a worktree of its own) | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

## Summary

The owner types the total from the printer's screen. printshop saves it with the moment it was entered, and from then on the
hour meter shows that number plus what's printed after it. The code that adds up printing since a moment exists already, so
older prints that come in later can't count twice. See [research.md](./research.md).

## Technical Context

**Language/Version**: Python 3 (standard library), TypeScript 7, Svelte 5, CSS

**Primary Dependencies**: none new

**Storage**: a new list, `readings`, in `data/care.json`. Nothing is converted.

**Testing**: `unittest` for the server, Vitest and `svelte-check` for the page, pictures on the demo

**Target Platform**: the printshop container; Safari first, then Chromium and Firefox

**Project Type**: web service and its page

**Performance Goals**: none new. It's one more sum over the prints that are added up already.

**Constraints**: nothing new is sent to the printer or Bambu; without a reading every number stays the same; page and server
go out together

**Scale/Scope**: six server files, about ten page files, the demo and the manual

## Constitution Check

*Checked before research and again after design: passes, without exceptions.*

| Principle | How |
|---|---|
| I. Files and history | Only a list is added to `care.json`; other fields stay. No print is added, changed or removed. |
| II. Read-only toward the printer | Nothing new is sent. The total is typed because the printer doesn't report it. |
| III. Closed by default | One new POST route, for the owner only by the check that covers every one. Guests get the total and its date. Serial numbers stay on the server. |
| IV. Small | No dependency, file or service. It extends the class that adds up hours. |
| V. Checked | Tests for the counting, whose reading it is, typed numbers and what guests get. Looked at on the demo. |
| VI. Calm and faithful | An existing kind of row in Settings, a step like the others in the wizard, and one changed line under the meter. Before and after pictures first. |

## Design

### 1. Counting (US1, US2): `maintenance.py`

- `Usage` takes the reading. `totals()` gives `known`, and `hours` from the reading and `seconds_since(at)`.
- `Maintenance` gets `reading()`, `set_reading()` and `claim_reading()`, by the rules in
  [data-model.md](./data-model.md#whose-it-is). `view()` only reads; it never writes.
- `parse_hours()` turns what was typed into a number, or refuses it.
- `care_view` in `printer.py` also passes the serial number that's `known` for a printer that was added again. It's used only
  for the reading, so which prints are whose doesn't change.

### 2. Changing it (US1): `web.py`, `state.py`, `server.py`

- `POST /api/setup/printer/hours`: see [contracts/http-api.md](./contracts/http-api.md). It needs `known`, so it asks for the same
  view of the printer that the state is made of, and doesn't add the hours up a second way.
- `server.py`: when a printer is saved, its reading gets the serial number (`printer_saved`).
- `guest_state` takes out `known` and the reading's `hours`.

### 3. Whether prints are still coming (US3): `bambu.py`

- `reading` in the account's view, true from `sync_soon()` until the history was tried, also when that failed or nobody is
  signed in.

### 4. Upkeep (US4): `maintenance.py`, `CareCard.svelte`

- A job by `hours` that was never marked counts `hours` if there's a reading, and says so with `all`. Its card then
  says "Not logged yet", and the hours "In total".

### 5. The page (US1, US3)

- **`setup/hours.ts`**: sends the number, and asks when it's below what's known, with `dialog.confirm`. Settings and the
  wizard both use it. `confirm` gets an optional word for "no", since "Keep it" doesn't fit: here it's "Go back".
- **`Settings.svelte`**: under each printer, a row "Hours on its screen" with an amount field, like "Running low under". Its small
  text is only where to look. It's a text field with a decimal keyboard (see research).
- **`Wizard.svelte`**: a last step, `hours`, "Has it printed before?", with one field, "Skip" and "Save". `afterPrinter` and the
  end of the account step lead there if a printer was added and has no reading. Signing in still says how many spools
  were found, and goes on.
- **What the step says** about known hours, in one line (`setup/asking.ts`): past prints are still coming in; how many hours
  were already found; or, with none, that it's for the hour meter.
- **`Maintenance.svelte`**: with a reading, the line under the meter is "Read from its screen Dec 27".
- **`models.ts`**: `hours` in each model's `help`, from the table in [research.md](./research.md#where-each-model-shows-it).

### 6. Demo and documents

- **`demo/server.ts`** answers the new route, keeps a reading for each place, and gives a printer that was deleted its own back.
- **`PRINTSHOP.md`**: "Printer hours and maintenance" says what a reading is, whose it is and what doesn't look at it.
  **`README.md`**: a line in setup. The README's screenshots wait for the next release.

**Order**: 1 and 2 with their tests, then Settings and the meter. That alone settles the issue. Then 3 with the wizard, then 4,
then the documents.

**Needs the owner's eye**: the row in Settings with two printers, the words of the wizard's step, and the line under the meter.

**Beside other work**: `012-in-app-updates` is being built in the usual worktree, and changes `Settings.svelte`, `state.py`,
`web.py`, `server.py` and `demo/server.ts` too. So this is built in a worktree of its own, and brought together with it before
landing.

## Project Structure

### Documentation (this feature)

```text
specs/013-existing-hours/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── contracts/http-api.md
├── quickstart.md
├── checklists/requirements.md
└── tasks.md        # made by /speckit-tasks
```

### Source Code

```text
app/server.py
app/printshop/{maintenance,printer,bambu,state,web}.py
tests/{test_maintenance,test_printers,test_setup,test_web}.py
web/src/
├── types.ts
├── setup/{Wizard.svelte,hours.ts,setup.test.ts}
├── shell/Settings.svelte
├── equipment/{Maintenance,CareCard}.svelte, equipment.test.ts
├── lib/{models,dialog.svelte}.ts
└── demo/{data,server,server.test}.ts
PRINTSHOP.md, README.md
```

**Structure Decision**: the change stays in the files that do this today. `setup/hours.ts` is new because two dialogs share it.
