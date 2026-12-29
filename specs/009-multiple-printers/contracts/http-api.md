# Contract: HTTP API

Every POST stays the owner's only. Errors are `{"error": "…"}` with 400, as now.

## Which printer

Requests about one printer have `printer`, its id. Without it: the only one if there's one, or else "Pick a printer".
An unknown id is "That printer is no longer set up". It is never guessed.

It applies to `/api/slot`, `/api/restore`, `/api/care`, `/api/part` (for `on` and `position`), `/api/part/use`
(which is in use), `/api/part/kit` and `/api/setup/printer`.

## `GET /api/state`

`model`, `printer`, `care` and `found` move into `printers`. The rest stays.

```json
{
  "printers": [
    {
      "id": "first",
      "name": "P2S",
      "model": "P2S",
      "printer": { "status": "online", "units": [], "job": null },
      "last": { "result": "finished", "ended": 1798480000 },
      "care": { "tasks": [] },
      "found": "X2D"
    }
  ],
  "parts": [{ "id": "…", "on": true, "in_use": { "first": 1 }, "for_models": ["A1"] }],
  "spools": [{ "id": "…", "loaded": "P3C, AMS 3P slot 4", "loaded_in": "k3f9" }]
}
```

- `printers` is empty when none is set up.
- `last` is the last print that ended, or null.
- `loaded` names the printer only when there are several. `loaded_in` is its id, or "".
- A slot whose spool is now in another printer has `spool: null`.
- **Guests** never get serial numbers, addresses, codes, `found`, `removed` or `seen_in`. For every printer: errors
  become "It may be off.", names of secret prints are blank, and so is the longest print's. `last` has no name.

## `GET /api/setup` (owner)

```json
{
  "printers": [{ "id": "first", "name": "P2S", "model": "P2S", "ams": "AMS 2 Pro",
                 "connection": { "ip": "…", "serial": "…", "has_code": true } }],
  "signed_in": true
}
```

## `POST /api/setup/printer`

As now, plus `printer`: an id to change that one, or `"new"` to add one. The reply has the printer's `printer` id,
also when the connection failed, so trying again changes it and doesn't add another. Connecting can change the id once,
when the serial number says it isn't the removed printer it was taken for.

- A serial that's another printer's: "That's your P2S, which is already set up". Nothing is saved.
- A serial of another model than was picked: as now, `mismatch`, for this printer only.

## `POST /api/setup/printer/name` — `{printer, name}`

## `POST /api/setup/printer/remove` — `{printer}`

Closes its connection and forgets its code. A print it was on ends as `unknown`. What it leaves is in the [data model](../data-model.md).

## `POST /api/part`

May have `for_models`: a list of models, or null to have it worked out again. With `on`, `printer` says where.
