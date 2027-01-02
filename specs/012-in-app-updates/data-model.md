# Data Model: Updates From Within Printshop

## Installed version: `app/dist/version.json`

Written when the page is built. Never served.

| Field | Meaning |
|---|---|
| `version` | `"1.6.0"`: this release, or the nearest one before it |
| `release` | `true` only when made by the release script |

Missing or unreadable means that it isn't on a release and the version is unknown.

## What a check found: `data/updates.json`

| Field | Meaning |
|---|---|
| `tried` | when a check was last tried |
| `worked` | when one last worked |
| `failures` | how many failed in a row: sets the wait, 1 hour doubling to 24 |
| `etag` | what GitHub said identifies this list |
| `releases` | published releases, newest first: `version`, `date`, `notes`, `url` |
| `seen` | the newest version whose notes the owner has opened |

- Only tags shaped `v<number>.<number>.<number>` count, without drafts and trial releases. Order is by number.
- At most 100 releases are kept, and 50,000 characters of notes for each.
- A failed check changes `tried` and `failures` only.
- It holds nothing that can't be fetched again. If it's damaged, the usual rule for data files applies.

**Worked out from it**

- **Newer**: the newest release has a higher number than the installed version.
- **Big**: its first number is higher than the installed one's.
- **Notice**: newer, and its version isn't `seen`.
- **Can install**: newer, not big, on a release, `UPDATES` is on, and no update is running.

## Setting: `check_updates` in `data/settings.json`

`true` unless turned off.

## In `.env`

| Name | Meaning |
|---|---|
| `UPDATES` | `1` when the page may install updates. Missing means setup hasn't asked yet, and counts as no. |
| `INSTALL_DIR` | this folder, for the commands the page shows |

## The `updates/` folder

Ignored by git, readable by its owner only.

| Path | Written by | The container |
|---|---|---|
| `ask/request` | server | reads and writes |
| `status/update.json` | helper | reads |
| `journal` | helper | can't see it |
| `next/` | helper: the release, unpacked | can't see it |
| `before/<version>-<date>/` | helper: copies of data files, the last 3 | can't see it |
| `update.log` | helper: raw output of the last 5 updates | can't see it |

Copied to `before/`: everything in `data/` except `saves/`, `thumbs/`, `photos/`, `backups/` and `no-prints/`. It includes the
secrets, so it has the same permissions as `data/`.

## An update: `status/update.json`

| Field | Meaning |
|---|---|
| `id` | the request it answers |
| `from`, `to` | versions |
| `step` | see below |
| `reason` | a code, when it ended badly |
| `at` | when this was written |

```text
checking → downloading → preparing → switching → starting → installed
    │            │             │          │           │
    └────────────┴─────────────┘          └─────┬─────┘
           refused or failed               going-back → put-back
        (printshop never stopped)                     → stuck
```

- `refused`: something was wrong before starting, such as files changed by hand. `failed`: a step before the switch didn't work.
- `stuck`: going back didn't work either. The page can't show it if printshop isn't running, so the log says it, and setup
  does when it's run again.

| `reason` | |
|---|---|
| `not-newest` | another release is the newest by now |
| `withdrawn` | there's no such release any more |
| `big` | needs the owner |
| `not-a-release` | this folder isn't on a release |
| `changed-by-hand` | files of printshop were changed |
| `not-a-successor` | the release doesn't follow from this one |
| `no-projects-folder` | the disk with the projects isn't connected |
| `no-docker` | Docker isn't running |
| `not-allowed` | the Mac app only: this account can't replace it |
| `offline` | GitHub can't be reached |
| `download`, `build` | that step failed |
| `switch` | the data couldn't be copied aside, or the files not put in place |
| `no-start` | the new version didn't answer in 2 minutes |
| `cut-off` | the computer or the helper stopped halfway |

An `id` with no answer after 10 seconds isn't a reason of the helper's: the server reports `no-helper`.
