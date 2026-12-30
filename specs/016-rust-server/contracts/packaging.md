# Contract: Packaging, Installing and Updating

What helpers and scripts of earlier releases rely on, and what changes behind it.

## Stays the same

- `./setup.sh`, `./update.sh`, `./passkey.sh`, `./preview.sh` and what they ask.
- `.env`, and every setting `compose.yaml` passes to the server.
- The containers `printshop` and `printshop-net`, their images `printshop:local` and `printshop-net:local`, port 8098 on this computer only, and every
  restriction on them.
- `data/`, `updates/`, `app/dist/` and `app/static/`.
- `update.sh`'s request and status formats ([the helper's contract](../../012-in-app-updates/contracts/helper.md)).

## Changes

| What | From | To |
|---|---|---|
| Built from | `docker/` | `server/` |
| Command | `python -B /app/server.py` | `printshop serve` |
| Health check | a line of Python | `printshop ping` |
| Stopping | takes Docker 10 seconds | at once (`STOPSIGNAL SIGKILL`), since every save replaces its file in one step |
| `passkey.sh` runs | `server.py passkey` | `printshop passkey` |
| `setup.sh` counts projects with | a line of Python | `printshop projects` |
| Published for | both processors on one machine | each on a machine of its kind, then joined (`.github/publish.sh`) |
| File permissions | a difference makes a computer build it all | the build sets them first, so that they don't matter |
| Named `latest` | every tag | releases for everyone only |

## Commands of the program

| Command | Does | Ends with |
|---|---|---|
| `printshop serve` | runs the server | an error if the library is damaged |
| `printshop passkey [reset]` | as `passkey.sh` today, with the same words | 0, or 1 with a message |
| `printshop ping` | asks the running server at `/api/ping` for up to 4 seconds | 0 or 1 |
| `printshop projects` | prints how many projects it can see | 0, or 1 if it can't read the folder |

## Test releases

`release.sh --test 1.7.0-test.1`, run on `rust`, makes a commit with the finished page and the tag `v1.7.0-test.1`. It doesn't touch `main`,
and its `compose.yaml` takes the ready-made containers with its own tag. On GitHub it's a pre-release. Its notes say how to install it, how to go back and what to report:

```bash
git fetch origin tag v1.7.0-test.1 && git checkout v1.7.0-test.1 && ./setup.sh
```

```bash
git checkout main && ./setup.sh
```

## `printshop-rust.local`

`rust-site.sh`, in the `rust` worktree: the new server as `printshop-rust`, on port 8094 of this computer only, with the made-up
household of `compare/site/`. Its two printers follow the clock through the same day of printing over and over, in `printshop-rust-printers`.
Both share the network of `printshop-rust-net`, whose firewall lets nothing in there start a connection to the internet, this
computer or anything at home, so they can't reach a real printer. They never see an installation's `data/`.

It has its own certificate, a block in the Caddyfile that only lets the home network in, and a Bonjour name. `rust-site.sh reset` makes the
household as new, and `rust-site.sh remove` takes all of it away.

## The trial on the P2S

`trial.sh start` and `trial.sh stop`: a second printshop with a copy of the data, without `bambu.json`, `auth.json` or `invite.json`, and with the projects
folder connected so that nothing can write to it. It has the access code in its copy of `printer.json`, so the copy is private, kept out
of git and deleted by `stop`. `trial.sh compare` lists where the two differ. It starts only after the owner says so.
