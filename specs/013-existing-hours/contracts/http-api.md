# Contract: Hours Already on the Printer

## `POST /api/setup/printer/hours` (new)

For the owner only, like every change.

| Field | Is |
|---|---|
| `printer` | Its id. Needed with several printers, as elsewhere |
| `hours` | The total as typed. `""` clears the reading |
| `sure` | `true` to save a total below the hours already known |

| Answer | When |
|---|---|
| `{"saved": true}` | Saved or cleared |
| `{"saved": false, "known": 1012.3}` | It's below `known` and `sure` wasn't sent. Nothing is written. |
| An error in words the page can show | Not a number, below 0, above 100,000, ambiguous, or a printer that's no longer set up. Nothing is written. |

| Typed | Read as |
|---|---|
| `968`, `968 h`, `968 hours` | 968 |
| `968.5`, `968,5` | 968.5 |
| `1 234`, `1'234`, `1,234.5`, `1.234,5` | 1234, 1234, 1234.5, 1234.5 |
| `1,234`, `1.234` | Refused: "Leave out the comma or point between thousands, like 1234" |
| `-1`, `abc`, `nan`, `100001` | Refused |

`hours` has to be in the body. Without it the request is refused, so that a mistake never clears a reading.

## `GET /api/state` (changed)

In each printer's `care`:

| Field | Is | Guests |
|---|---|---|
| `hours` | As in [data-model.md](../data-model.md#hours-printed) | the same |
| `known` | Hours of the known prints | left out |
| `reading` | `{hours, at}`, or `null` | `{at}` only, or `null` |
| `tasks[].all` | `true` if a job counts all hours printed | the same |

In `cloud`: `reading` is `true` while the account's past prints are still to be read. For guests it's always `false`.

Serial numbers aren't in any of these.
