# Contract: Updates, Between the Page and the Server

All of it is for the owner only. A guest gets 403 and a stranger 401, as everywhere. Every POST needs the `X-Printshop` header, as
today. Errors are `{"error": "a sentence"}`.

## `GET /api/state`: new field `update`

```json
{
  "version": "1.6.0",
  "release": true,
  "newest": "1.6.1",
  "notice": true,
  "progress": { "id": "3f9a01bc", "from": "1.6.0", "to": "1.6.1", "step": "preparing", "reason": "", "at": 1798579565 }
}
```

- `newest` is `""` when there's nothing newer. `progress` is `null` when there never was an update.
- `guest_state` removes the whole field.

## `GET /api/updates`

What the dialog shows.

```json
{
  "tried": 1798579565,
  "worked": 1798579565,
  "releases": [{ "version": "1.6.1", "date": "2027-01-04", "notes": "…", "url": "https://github.com/…", "big": false }],
  "install": "yes",
  "commands": ["cd '/Users/me/printshop'", "git pull", "./setup.sh"]
}
```

- `releases` has only those after the installed version, newest first.
- `install` is `yes`, or why not: `off` (setup said no, or hasn't asked), `big`, `not-a-release`, `current` or `running`.

## `POST /api/updates/check`

Checks now, and answers like `GET /api/updates`. 502 with a sentence if GitHub can't be reached. Two checks within 10 seconds are
one.

## `POST /api/updates/seen` `{"version": "1.6.1"}`

Takes the notice away for that version. Answers `{"ok": true}`.

## `POST /api/updates/install` `{"version": "1.6.1"}`

- 200 `{"id": "3f9a01bc"}` once the helper has answered. Follow `update.progress` in the state from there.
- 409 if the version isn't the newest known, an update is running, or `install` isn't `yes`.
- 503 `{"error": "…", "code": "no-helper"}` if the helper didn't answer in 10 seconds. The request has been taken back.

## `POST /api/settings` `{"check_updates": false}`

A new field of the existing route.
