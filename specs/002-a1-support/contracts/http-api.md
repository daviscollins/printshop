# Contract: changes to the HTTP API

No new route. Changes to [001's contract](../../001-p1s-support/contracts/http-api.md):

## `POST /api/setup/printer`
- `model` may be `A1`.
- `ams` must be one the model takes, else 400 "Pick your AMS".
- On `mismatch`, the found model is saved, with `ams` only if that model takes it. The page then
  returns to the first step if the AMS no longer fits.
- A `030` serial is refused as an unsupported printer. The message lists all supported models.

## `GET /api/state`
- `model` may be `A1`; `printer.units[].model` may be `AMS lite`.
- `care.tasks` leaves out jobs for AMS units that aren't in use.
- Guests get nothing new.
