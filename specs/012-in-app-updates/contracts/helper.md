# Contract: The Helper

`update.sh`, beside `setup.sh`. It runs as the owner's user, started by launchd or systemd when `updates/ask/request` appears and
when the computer starts. An older helper has to understand a newer server's request and the reverse, so the two formats here only
ever gain fields.

## Request: `updates/ask/request`

Written by the server in one step (a temporary file, then a rename). Two lines:

```text
3f9a01bc
1.6.1
```

- Line 1 is 8 characters of `0-9a-f`, line 2 `<number>.<number>.<number>`, or `test` from setup.
- Anything else, a link, a folder or more than 100 bytes is deleted without an answer.
- The helper deletes the request before it starts, so it runs once. The server deletes it if there's no answer in 10 seconds.

## Answer: `updates/status/update.json`

Fields and codes are in [data-model.md](../data-model.md#an-update-statusupdatejson). Replaced in one step at every change. It holds only
versions, codes, times and the id, never output of a command. For `test` the helper writes `status/test`: the id, then `ok` or `no-docker`.

## Steps

| Step | What it does | If it fails |
|---|---|---|
| `checking` | Docker runs. `releases/latest` is the requested version. Not big. `HEAD` is exactly a release's tag, tracked files are unchanged. | `refused`, nothing changed |
| `downloading` | Fetches the tag from the project's own address. It must descend from `HEAD`. Unpacks it into `updates/next`. | `failed`, cleans up |
| `preparing` | Gives the current images a second name. Builds the new ones. Tries connecting the projects folder in a container that does nothing else. | `failed`, images get their names back |
| `switching` | Stops `printshop`. Copies the data files. Moves the folder to the tag. | goes back |
| `starting` | Runs the new `setup.sh --update`. Waits up to 2 minutes for the page. The containers are made anew, so what answers is the new version. | goes back |
| `installed` | Removes `updates/next`, the second names, and all but the last 3 copies. | only logged |
| `going-back` | Folder to the old commit, images to their names, containers started, then the same wait. | `stuck` |

## Rules

- One at a time: `updates/journal` says which step it's at, with the old commit. `setup.sh` run by hand looks at it too.
- Started with an unfinished journal and no helper running: before `switching` it cleans up and reports `cut-off`. From `switching`
  on, it goes back. It waits for Docker as long as needed first.
- A request older than about 2 minutes is thrown away: nobody expects it any more.
- Going back can be done twice in a row without harm, since it may be cut off as well.
- The script is read whole before it does anything, because the switch replaces it.
- It keeps the Mac awake while it works.
- It never uses `sudo`, never opens a port, and reads nothing from the container but the request.

## `setup.sh`

| Call | |
|---|---|
| `./setup.sh` | as today, and asks once about updates, on a release |
| `UPDATES=1 ./setup.sh`, `UPDATES=0 ./setup.sh` | answers it, or changes the answer |
| `./setup.sh --update` | only for the helper: starts what's prepared, with `.env` as it is. Asks nothing, uses no `sudo`, and leaves Caddy and `/etc/hosts` alone |
