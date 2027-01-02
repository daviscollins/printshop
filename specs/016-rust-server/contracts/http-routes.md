# Contract: What the Server Answers, and to Whom

This is the answer list of the spec (FR-009, SC-005). Contents and wording are as today's server has them, and the comparison
checks that. `server/printshop/tests/answer_list.rs` reads this list, and fails if it isn't the same as the server's own.
`compare/visitors.py` asks a running server for all of it, as every kind of visitor.

- **Anyone**: also strangers at the public address.
- **Guests**: guests and the owner. "Less" means a guest gets a smaller answer, or a refusal for what's hidden.
- **Owner**: the owner only. It's what a route is when it doesn't say.

At home, without the public address, every visitor is the owner.

## Looking: `GET` and `HEAD`

| Path | Who | Notes |
|---|---|---|
| `/api/ping` | anyone | also for a host name it doesn't know |
| `/`, and the page's own addresses | anyone | a stranger gets the sign-in page, a guest the page marked for guests |
| `/icon.svg`, `icon-180.png`, `icon-192.png`, `icon-512.png`, `icon-mask.png`, `apple-touch-icon.png`, `app.webmanifest` | anyone | |
| `/https`, `/printshop-local.crt` | anyone | only with `LOCAL_HTTPS` |
| `/get/<token>/<name>` | anyone | one file, for 5 minutes |
| `/assets/<name>` | guests | only known kinds of files |
| `/api/state` | guests, less | |
| `/api/projects` | guests, less | `?rev=` gives `{"same": true}` when nothing changed |
| `/api/usage` | guests, less | refused if the owner hid it |
| `/api/catalog` | guests | |
| `/file/<path>` | guests, less | `Range` is supported |
| `/save/<sha>/<name>`, `/thumb/<sha>`, `/photo/<key>` | guests, less | |
| `/api/guests`, `/api/setup`, `/api/updates` | owner | |

## Changing: `POST`

Every one needs the `X-Printshop: 1` header, a known host name and, at the public address, the right `Origin`.

| Path | Who | Notes |
|---|---|---|
| `/api/auth/start`, `add-start`, `login`, `add`, `guest`, `out` | anyone | only at the public address |
| `/api/spool`, `/api/spool/finish`, `/api/spool/reopen`, `/api/use`, `/api/delete`, `/api/slot`, `/api/restore`, `/api/low` | owner | |
| `/api/part`, `/api/part/use`, `delete`, `arrived`, `kit` | owner | |
| `/api/order/read` | owner | the body is the file, up to 25 MB, one at a time |
| `/api/order/add`, `/api/order/arrived` | owner | |
| `/api/setup/printer`, `/api/setup/printer/name`, `hours`, `remove` | owner | |
| `/api/setup/bambu/code`, `/api/setup/bambu/login`, `/api/sync` | owner | |
| `/api/care`, `/api/settings` | owner | |
| `/api/updates/check`, `seen`, `install` | owner | |
| `/api/guest/new`, `/api/guest/remove` | owner | |
| `/api/project/upload` | owner | the body is the file |
| `/api/project/new`, `edit`, `file`, `piece`, `favorite`, `drawer`, `photo`, `small`, `preview`, `move`, `convert`, `restore`, `print`, `link` | owner | `preview` takes up to 650 kB |

Other bodies are JSON objects of up to 100 kB, or 40 kB for signing in. A path that isn't listed is a 404, given only after the
visitor was checked. Refusals are `{"error": "<what the page shows>"}` with the same status as today.

## Every answer

`Cache-Control`, `X-Content-Type-Options`, `X-Frame-Options`, `Referrer-Policy`, and for files `Content-Security-Policy` and
`Content-Disposition`, are as today. The comparison covers headers too, except `Date`.
