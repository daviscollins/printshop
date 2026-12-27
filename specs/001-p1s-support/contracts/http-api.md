# HTTP routes

All need the owner. Guests get 403, strangers 401, and POSTs need `X-Printshop: 1` as now.
No reply, log line or error holds an access code, token or emailed code.

## GET /api/setup
`{model, ams, connection: {ip, serial, has_code} | null, signed_in}`

## POST /api/setup/printer
Body `{model, ams?, ip?, serial?, code?}`. `ams` is `AMS 2 Pro`, `AMS` or `AMS HT`; it's saved and listed as set
up. `code` empty with a saved connection keeps the saved code.

| Case | Reply | Saved |
|---|---|---|
| no connection fields | `{saved: true, connected: false}` | model |
| serial is another supported model | `{saved: true, connected: false, mismatch: "P1S"}` | that model, not the picked one; no connection |
| serial is a known unsupported model | 400, "only the P2S and P1S" | nothing |
| connects | `{saved: true, connected: true}` | model and connection |
| no answer or wrong code | `{saved: true, connected: false, problem}` | model; no new connection |

A model not yet offered is treated as unsupported. 400 for an unknown model, a malformed serial or an address that is not private.
A kept code is sent only if the certificate matches the saved `pin`; else ask for the code again.

## POST /api/setup/bambu/code
Body `{email}`. Asks Bambu to email a code, at most once a minute.

## POST /api/setup/bambu/login
Body `{email, code}`. Saves the token and starts a sync. Reply `{spools: n}`.
400 with Bambu's message, including authenticator-app accounts.

## Changes to GET /api/state
`model: "" | "P2S" | "P1S"`, also for guests. `printer.live` omits readings the model lacks.

## Demo
The same routes, answered in the browser from made-up data. Nothing typed leaves the page. A hint
in the demo names made-up values that play out a wrong access code, a printer that is off and a
mismatched model; anything else succeeds (FR-024).
