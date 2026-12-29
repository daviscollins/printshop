# Data Model: Hours Already on the Printer

## Reading

In `data/care.json`, a new list at the top. The file's other fields stay as they are.

```json
"readings": [
  {"printer": "first", "model": "P2S", "serial": "…", "hours": 968, "at": 1798500000}
]
```

| Field | Is |
|---|---|
| `printer` | printshop's id for it |
| `model` | the model when it was entered |
| `serial` | its serial number, or `""` until it's known. Never sent to the page or logged |
| `hours` | what its screen said, 0 to 100,000 |
| `at` | when it was entered, in seconds since 1970 |

A missing or damaged list, or an entry without sensible `hours` and `at`, counts as no reading. It's left in the file.

### Whose it is

For a printer with an id, a model and perhaps a serial number (`serial`, or `known` for one that was added again), the first of
these that matches, and the newest if several do:

1. the same serial number, whatever the id and model
2. no serial number in the entry, and the same id and model
3. no serial number for the printer, and the same id and model

| What happens | Its reading |
|---|---|
| The model is corrected | stays (1) |
| Entered first, connected later | stays (2), and gets the serial number when the connection is saved |
| Another machine of the same model takes its place | not used, since the serial number differs |
| Another model is picked | not used, and used again when the old one is back (1 or 3) |
| Deleted and added again | comes back (1 or 3) |

### Changes

- **Enter or replace**: takes out the one that matches and adds the new one, with `at` now.
- **Clear**: takes out the one that matches.
- **A connection is saved**: an entry of that id and model without a serial number gets it. If there's already one for that
  serial number, the newer of the two stays.

## Hours printed

Worked out on every view, never saved:

| | Hours |
|---|---|
| `known` | all known prints from start to end, with the running one so far. What `hours` is today |
| `hours`, without a reading | `known` |
| `hours`, with one | the reading, and what was printed after `at` |

`month`, `daily`, `prints`, `good`, `kg`, `meters`, `longest` and `since` don't look at the reading.

## Upkeep by hours

| The job was marked as done | It counts |
|---|---|
| no, and there's a reading | `hours`, all of them |
| no, without a reading | as today |
| yes | the known prints since that date, as today |
