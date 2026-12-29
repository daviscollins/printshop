# Implementation Plan: Updates From Within Printshop

**Branch**: `012-in-app-updates` (worked on in `next`) | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

## Summary

The server asks GitHub once a day which releases there are, and the page shows them. To install one, the server leaves a
small request in a folder that only it writes to. macOS or Linux notices the file and starts the helper, a script on the
computer that looks the release up again by itself, prepares everything beside the running version, switches, and goes back
if the new one doesn't answer. The server gets no access to Docker, to its own code or to the helper. See
[research.md](./research.md) for what was tried and what was turned down.

## Technical Context

**Language/Version**: Python 3 (standard library), TypeScript 7, Svelte 5, CSS, and Bash 3.2 for the helper, like `setup.sh`

**Primary Dependencies**: none new. The helper uses `git`, `curl` and `docker`, which installing already needs.

**Storage**: `data/updates.json` (what the last check found); `updates/` beside `data/` (request, progress, copies)

**Testing**: `unittest` for the server; Vitest and `svelte-check` for the page; a new script that runs the helper on throwaway
repositories with a stand-in for Docker; real updates in a Linux machine under OrbStack

**Target Platform**: macOS with launchd, and Linux with systemd. Elsewhere the page shows the commands.

**Project Type**: web service, its page, and a script on the computer

**Performance Goals**: an ordinary update under 5 minutes, with printshop away for under 1 (SC-003, not measured yet)

**Constraints**: containers keep every restriction; nothing from the container is trusted; no password or question during an
update; every step can be cut off

**Scale/Scope**: one server module, one script, one dialog, `setup.sh`, `compose.yaml`, the release script, the demo and
three documents

**Depends on**: issue 3, which puts the finished page in each release commit on `main`

## Constitution Check

*Checked before research and again after design: passes, with one addition to justify under Complexity Tracking.*

| Principle | How |
|---|---|
| I. Files and history | The projects folder isn't touched. Data files are copied aside before a new version first starts, and never put back by themselves. |
| II. Read-only toward the printer | Nothing new is sent to the printer or Bambu. Checks go to GitHub, once a day, and wait longer after failures. |
| III. Closed by default | New routes are for the owner only, and `guest_state` drops the new field. Containers keep their restrictions. The server gets two folders: one it writes requests to, and one it can only read. No secrets reach the page: the helper reports fixed codes, never raw output. |
| IV. Small | No dependency, no server, nothing that runs all the time. The helper starts when there's a request and ends after it. Notes are drawn by a few lines of our own. |
| V. Checked | Every step of an update is made to fail in tests. Real updates and a power cut are tried in a Linux machine. |
| VI. Calm and faithful | The notice, dialog and steps are shown as pictures on the demo before anything lands. |

## Design

### 1. Which version this is (US1)

- The release script writes `app/dist/version.json` with the number and `"release": true`. Every other build writes the nearest
  release and `"release": false`. On `dev` that's told by a release's second parent, since its tag is on a merge on `main`. The version travels with the page, so it's right after an update, a rollback, `git pull` or
  a build by hand, and the container doesn't need git.
- `/assets/` is the only part of `app/dist` that's served, so the file itself can't be fetched. A test holds that.

### 2. Checking (US1): `app/printshop/updates.py`

- A thread asks GitHub's API for the list of releases a day after the last check that worked, and soon after starting if that's
  overdue. It sends no version, name or token. An unchanged list costs GitHub nothing (`ETag`). After a failure it waits an
  hour, doubling to a day.
- Drafts, trial releases and tags not shaped like `v1.2.3` are dropped. Versions are compared as three numbers.
- What it found is kept in `data/updates.json`: see [data-model.md](./data-model.md). The daily check is a switch in
  `settings.py`, `check_updates`, on at first.
- `state()` gets a small `update` for the owner: version, whether there's a newer one, whether it was looked at, and the
  progress of an update. Notes come separately, from `/api/updates`. See [contracts/http-api.md](./contracts/http-api.md).

### 3. Asking for an update (US2): `updates.py`, `web.py`

- `POST /api/updates/install` names the version the owner was shown. The server refuses a big release, anything but the
  newest, and an installation that isn't on a release. Then it writes the request file. The helper checks all of it again.
- If the helper hasn't answered in 10 seconds, the server takes the request back and the page shows the commands.

### 4. The helper (US2, US3): `update.sh`

The whole contract, with its steps, is in [contracts/helper.md](./contracts/helper.md). In short:

1. **Look**: reads the request, which can only be a version number. Asks GitHub which release is the newest and stops unless
   it's the same. Checks that this folder is on a release, has no changes by hand, and that the new one follows from it.
2. **Prepare**, with the old version running: fetches the release from the project's own address, unpacks it to the side, keeps
   the current images under another name, builds the new ones, and checks that the projects folder can still be connected.
3. **Switch**: stops the `printshop` container, copies the data files, moves the folder to the release, and starts it with
   `setup.sh --update`.
4. **Confirm**: within 2 minutes the page has to load and the server has to say it's the new version.
5. **Go back** if anything from step 3 on fails: folder, images and containers as they were.

- **Cut off at any point.** Before each step it writes down where it is. The container is stopped on purpose during the
  switch, so Docker doesn't start a half-changed version after a power cut. The helper also runs when the computer starts,
  waits for Docker, and goes back if a switch was unfinished. It never tries to finish one.
- **Fixed codes only.** The page gets a step and a reason from a list, and has the sentences for them. Raw output goes to
  `updates/update.log`, which the container can't see.

### 5. Setup (US4): `setup.sh`, `compose.yaml`

- Asks once, "Let the page install updates?", keeps the answer in `.env` as `UPDATES`, and takes `UPDATES=0` or `1` like its
  other options. No answer is no.
- Yes adds a LaunchAgent (`local.printshop-update`) or a systemd user path unit, then sends a test request to see that it
  answers. No removes it. On Linux, running while nobody is signed in needs "lingering", which setup turns on. Without
  systemd, or if the test gets no answer, setup says so and the page shows the commands.
- `setup.sh --update` starts what's prepared and asks nothing. It uses `.env` as it is and doesn't work out the projects
  folder again: from the background macOS may hide iCloud Drive, and setup would then turn projects off.
- It leaves Caddy and the computer's name alone. A release that needs a change there is a big one.
- `compose.yaml` gets `updates/ask` (read and write) and `updates/status` (read only), and `INSTALL_DIR`, so the page can show
  commands with the right folder. `preview.sh` has neither folder, so it never offers to install.
- `setup.sh` run by hand waits its turn if an update is running.

### 6. The page (US1 to US4)

- **`shell/Updates.svelte`**, a dialog: your version, the new one, the notes of all releases since, then the install button or
  the commands. While it installs, the steps take the place of the button.
- **`shell/Footer.svelte`**: "Update available" beside Settings. It goes once the dialog has been opened for that release.
- **`shell/Settings.svelte`**: "Updates", with the version, the last check, "Check for updates", and the daily check's switch.
- **`lib/notes.ts`** turns notes into headings, lists, bold, code and links, as data that Svelte draws. Notes are never
  inserted as HTML. Pictures become links.
- **While printshop restarts**, the page knows it from the last step it saw, so it says "Restarting" rather than "Lost
  connection". After 5 minutes it says to look at the computer.
- **Afterwards**, a page that sees another version than it started with reloads. If a dialog is open or something is being
  typed, it offers a "Reload" button instead.

### 7. Demo, releases and documents

- **Demo**: a made-up update to read and install, with a scene for a failed one. It contacts nobody.
- **Release script**: writes `version.json`. `PRINTSHOP.md` adds what "big" now decides: any release that needs a change to
  Caddy or setup, or whose data the version before can't read, is a big one.
- **`README.md`**: updating from the page, the helper, how to turn it off, and that Linux is beta. **Release notes** of the
  first release with this say it's the last one to install by hand, and that setup will ask.

**Order**: 1 and 2 with the page for US1, which is useful by itself and can be released first. Then the helper with its tests,
then setup, then the page for US2 and US3. The last three go out together. Documents last.

**Needs the owner's eye**: the notice in the footer, the dialog, the steps, and the words for a failure.

**Needs the owner's decision**: turning on GitHub's immutable releases for the repository, which locks a release's tag once it's
published ([research.md](./research.md#5-is-it-really-the-projects-release)). It's off today.

## Project Structure

### Documentation (this feature)

```text
specs/012-in-app-updates/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── contracts/{http-api,helper}.md
├── quickstart.md
├── checklists/requirements.md
└── tasks.md        # made by /speckit-tasks
```

### Source Code

```text
update.sh                                   # new: the helper
setup.sh, compose.yaml, .gitignore
app/server.py
app/printshop/updates.py                    # new
app/printshop/{settings,state,web,config}.py
tests/test_updates.py, tests/test_web.py    # new, and guests and routes
tests/update_helper.sh                      # new: runs on the computer, not in the image
web/vite.config.ts                          # writes version.json
web/src/
├── types.ts, store.svelte.ts
├── lib/notes.ts, notes.test.ts             # new
├── shell/Updates.svelte                    # new
├── shell/{Footer,Settings}.svelte
└── demo/{data,server,scenarios}.ts
PRINTSHOP.md, README.md, and the release script from issue 3
```

**Structure Decision**: the helper is one script beside `setup.sh`, and the server's side is one module. The rest goes in the
files that do this today.

## Complexity Tracking

| Addition | Why it's needed | Simpler alternative, and why not |
|---|---|---|
| A script on the computer that acts on a request from the page | The containers can't change their code or restart themselves, and mustn't be able to (principle III) | Giving the container Docker's socket is less work, but whoever got into the page would then control the whole computer |
| Two more folders shared with the container | The request has to get out and the progress has to get in | Using `data/` for both: the container could then swap the progress file for a link and have the helper write somewhere else |
