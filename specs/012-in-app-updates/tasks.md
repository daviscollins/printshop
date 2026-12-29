---
description: "Tasks for updates from within printshop"
---

# Tasks: Updates From Within Printshop

**Input**: the documents in `specs/012-in-app-updates/`

**Tests**: included, because the constitution requires them for a change in server or page logic. Within a story they come first,
and are seen to fail.

**Where to work**: the dev worktree (`.claude/worktrees/dev`), on `next`. What can be seen is tried on the dev demo
(`./dev-site.sh`), with pictures. Nothing lands on `dev` until the owner approves. `setup.sh` and `update.sh` are never run for real
in the owner's folder or against the owner's containers.

**Speed**: the server's tests, `npm run check`, `npm test` and `tests/update_helper.sh` don't depend on each other. "All the
checks" below means the four of them, started at the same time.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: different files and no unfinished dependency, so it can be done alongside others
- **[Story]**: the user story in [spec.md](./spec.md)

## Phase 1: Setup

- [X] T001 Check that `next` holds the fix for issue 3 (`release.sh`, commit 6ac6759 or what became of it) and is otherwise level with `dev`. Leave the uncommitted change to `specs/006-filament-usage/research.md` there alone, and bring `specs/012-in-app-updates/` into the worktree
- [X] T002 [P] Record a passing start: the server's tests, `npm run check` and `npm test` in `web/`, at the same time
- [X] T003 [P] Take "before" pictures of the footer and the Settings dialog on the demo, on a computer and a phone. Keep them outside the repository

## Phase 2: Foundational

**Goal**: printshop knows which version it is. Every story needs that.

- [X] T004 Write `version.json` into the built page from `web/vite.config.ts`, with the fields of `data-model.md` (Installed version: `version`, `release`). A release is told by the variable `PRINTSHOP_RELEASE`; any other build asks git for the nearest tag, and leaves `version` empty without git. The demo's build gets none
- [X] T005 Set `PRINTSHOP_RELEASE` in `release.sh`, and stop it if the finished `app/dist/version.json` doesn't hold that number. Try it on a throwaway clone: two releases in a row, the second descending from the first
- [X] T006 Test in `tests/test_updates.py` reading the version: a release, a build by hand, missing and damaged. Test in `tests/test_web.py` that nobody can fetch `version.json`, by `/assets/` or otherwise
- [X] T007 Read it in a new `app/printshop/updates.py`, with the file's place in `app/printshop/config.py`

## Phase 3: User Story 1 - Know when there's an update (P1)

**Goal**: a quiet notice, the notes, and a way to check. Useful without anything after it.

**Independent test**: with made-up lists of releases, an older version shows the notice and all the notes since, the newest says it's
up to date, and one without internet says that it couldn't check.

- [X] T008 [P] [US1] Test checking in `tests/test_updates.py`, with a made-up GitHub: drafts, trials and odd tags dropped; 1.10.0 newer than 1.9.0; a withdrawn release; an unchanged list; refused and unreachable; the waits after failures; a check overdue after sleep; the daily check turned off; a failed check never reading as up to date; nothing about the installation in what's sent
- [X] T009 [P] [US1] Test the routes in `tests/test_web.py`: `/api/updates`, `/check` and `/seen` by `contracts/http-api.md`, refused to guests and strangers, and no `update` field in a guest's state
- [X] T010 [P] [US1] Test notes in `web/src/lib/notes.test.ts`: the real notes of v1.5.0, code blocks, a picture as a link, HTML and `javascript:` links as plain text, and notes that are empty
- [X] T011 [US1] Write checking in `app/printshop/updates.py`: one request, the daily thread, the waits, and `data/updates.json` with `tried`, `worked`, `failures`, `etag`, `releases` and `seen` as `data-model.md` (What a check found) defines and limits them. Work out newer, big and notice by the list under it
- [X] T012 [US1] Add `check_updates` to `app/printshop/settings.py` as `data-model.md` (Setting) defines it, with a test in `tests/test_settings.py`
- [X] T013 [US1] Add the three routes to `app/printshop/web.py`, `update` to `state()` and its removal to `guest_state()` in `app/printshop/state.py`, and start the thread in `app/server.py`. Until T031, `install` is always `off` unless another reason applies
- [X] T014 [US1] Write `INSTALL_DIR` to `.env` in `setup.sh` and pass it on in `compose.yaml`, as `data-model.md` (In `.env`) defines it. Quote it in the commands so that a folder with a space or an apostrophe works, with a test in `tests/test_updates.py`. Without it, leave out the `cd` line and say to go to printshop's folder
- [X] T015 [P] [US1] Turn notes into data for the page in `web/src/lib/notes.ts`, never as HTML
- [X] T016 [US1] Add the types to `web/src/types.ts`, and a made-up update with notes for two releases to `web/src/demo/data.ts` and `web/src/demo/server.ts`, with a test in `web/src/demo/server.test.ts`
- [X] T017 [US1] Make the dialog in `web/src/shell/Updates.svelte`: both versions, the notes newest first, and the commands with a way to copy them. Say so when it isn't on a release, when a release has no notes, and when it needs a hand (big)
- [X] T018 [US1] Put "Update available" beside Settings in `web/src/shell/Footer.svelte`, for the owner only. It goes once the dialog was opened for that release, and doesn't move what's beside it
- [X] T019 [US1] Add "Updates" to `web/src/shell/Settings.svelte`: the version, when a check last worked, "Check for updates", and the switch
- [X] T020 [US1] Run all the checks. Go through quickstart.md, part 2, steps 1, 5 and 6, measure the edges, and show the owner before and after pictures

## Phase 4: User Story 2 - Install it from the page (P1)

**Goal**: two clicks, and the page comes back as the new version.

**Independent test**: `tests/update_helper.sh` goes from 1.0.1 to 1.1.0 with a stand-in for Docker, and the demo plays an installation
from start to finish.

- [X] T021 [US2] Start `tests/update_helper.sh`: throwaway repositories and stand-ins as in quickstart.md, part 1, each case in a folder of its own so they can run at the same time, and all of them within about a minute. First cases: an ordinary update, and every bad request in `contracts/helper.md` (Request)
- [X] T022 [P] [US2] Test asking in `tests/test_updates.py` and `tests/test_web.py`: each answer of `/api/updates/install` in `contracts/http-api.md`, the request file written in one step, taken back after 10 seconds, two at once, and progress that's damaged, missing or from an older helper
- [X] T023 [US2] Write `update.sh` up to the switch: read and delete the request, one at a time, the journal, `checking`, `downloading` and `preparing`, by `contracts/helper.md`. The project's address is written in it; only the tests can name another, through its environment
- [X] T024 [US2] Write `switching`, `starting` and `installed` in `update.sh`, with the copies in `updates/before/` as `data-model.md` (The `updates/` folder) lists them: links copied as links, permissions kept, the last 3 kept
- [X] T025 [US2] Write `status/update.json` from `update.sh` with the `step` and `reason` codes of `data-model.md` (An update), and nothing else a command printed. Raw output goes to `updates/update.log`
- [X] T026 [US2] Add `--update` to `setup.sh`, by `contracts/helper.md` (`setup.sh`): `.env` as it is, no questions, no `sudo`, Caddy and `/etc/hosts` left alone. Reuse the check from issue 3 that the page loads
- [X] T027 [US2] Add `updates/ask` and `updates/status` to `compose.yaml` with the access in `data-model.md` (The `updates/` folder), make both in `setup.sh` before Docker would, and ignore `updates/` in `.gitignore`. Check that `compose.preview.yaml` gets neither
- [X] T028 [US2] Add asking and following to `app/printshop/updates.py`, and the route to `app/printshop/web.py`
- [X] T029 [US2] Add the button, its confirmation and the steps to `web/src/shell/Updates.svelte`, with the sentence about a running print
- [X] T030 [US2] In `web/src/store.svelte.ts`, say "Restarting" instead of "Lost connection" during an update, and reload when the version has changed, or offer "Reload" when a dialog is open or something is being typed. Put the decision in a function with a test
- [X] T031 [US2] Work out `install` in `app/printshop/updates.py` in full, as `contracts/http-api.md` lists it, and show the matching words in `web/src/shell/Updates.svelte`
- [X] T032 [US2] Play an installation in `web/src/demo/server.ts`, with a scene in `web/src/demo/scenarios.ts`

## Phase 5: User Story 3 - A failed update leaves printshop working (P1)

**Goal**: whatever goes wrong, a whole version runs, and the page says what happened.

**Independent test**: every reason code comes up in `tests/update_helper.sh`, and killing the helper in each step ends on one whole
version.

- [X] T033 [US3] Add the failures to `tests/update_helper.sh`: every `reason` in `data-model.md` (An update), the folder and images as before afterwards, changes to the data during the update kept, a helper killed at the start and in the middle of each step, going back that's cut off as well, and going back that fails
- [X] T034 [US3] Write going back in `update.sh`: folder, images, containers, the wait, `put-back` and `stuck`. Doing it twice does no harm
- [X] T035 [US3] Pick up an unfinished journal when `update.sh` starts, by `contracts/helper.md` (Rules), waiting for Docker first
- [X] T036 [US3] Make `setup.sh` wait for a running update, and say so when the last one ended in `stuck`
- [X] T037 [P] [US3] Write a sentence for every reason in `web/src/shell/Updates.svelte`, or a file beside it, with how to try again and the commands. A test holds that every code in `web/src/types.ts` has one
- [X] T038 [US3] Add a failed update to `web/src/demo/scenarios.ts`. Go through quickstart.md, part 2, steps 2 to 6, and show the owner pictures of the steps and of a failure

## Phase 6: User Story 4 - Choose whether the page may install (P2)

**Goal**: setup asks once, and the answer decides whether there's a helper at all.

**Independent test**: yes, no and no answer, on a Mac and on Linux, with what the page offers and what's left on the computer.

- [X] T039 [US4] Ask in `setup.sh`, and keep the answer as `UPDATES` in `.env`, as `data-model.md` (In `.env`) defines it. Pass it on in `compose.yaml`
- [X] T040 [US4] On a Mac, add or remove the LaunchAgent `local.printshop-update` from `setup.sh`: watching `updates/ask`, starting at login, with `ThrottleInterval` 1
- [X] T041 [US4] On Linux, add or remove the systemd user units from `setup.sh`, with lingering. Without systemd, say that the page will show the commands
- [X] T042 [US4] Send the `test` request from `setup.sh` and answer it in `update.sh`, by `contracts/helper.md`. Say plainly when there's no answer, naming Documents and Desktop as a likely cause on a Mac
- [X] T043 [US4] Make a Linux machine under OrbStack with Docker, git and curl, and see that printshop's containers run in it, firewall included. If they can't, stop and tell the owner what else would do
- [X] T044 [US4] Go through quickstart.md, part 3, in that machine: a real update, one that fails, stopping the machine in three steps, the answers to setup, and what the container can't reach. Write the times and the answers to `research.md`, section 9. Remove the machine afterwards
- [X] T045 [US4] Go through quickstart.md, part 4, with a second copy on this Mac under names and a port of its own, and take it away again. The owner's containers, LaunchAgents, Caddyfile and `/etc/hosts` are the same before and after

## Phase 7: Polish

- [X] T046 [P] Update `PRINTSHOP.md`: `update.sh` and `updates/`, `version.json`, the routes, the setting, how to turn the helper off, and what makes a release a big one
- [X] T047 [P] Update `README.md`: updating from the page, by hand, the question in setup, and that Linux is beta
- [X] T048 [P] Add `update.sh` and its place between the containers and the computer to `ARCHITECTURE.md`
- [X] T049 Read `update.sh`, the request, the routes and the notes once more as an attacker who has taken over the container, against `research.md`, section 2, and FR-022 to FR-027 in `spec.md`
- [x] T050 Go through the edge cases in `spec.md`, and note which ones only a test covers. Done 2026-12-29: all 14 are covered by `tests/test_updates.py`, `tests/update_helper.sh`, `updates.test.ts` or `notes.test.ts`. Only the notice, an update and a failed one were also seen on the demo
- [x] T051 Run all the checks once more, then `./dev-site.sh`. The owner tries it on the dev demo and approves (SC-008). Approved 2026-12-29
- [x] T052 Ask the owner whether to turn on immutable releases for the repository (`research.md`, section 5), before the first release with this. It was already on when checked on 2026-12-29
- [x] T053 Draft what the notes of that release have to say, in `specs/012-in-app-updates/release-notes.md`: it's the last update by hand, setup will ask about the helper, and Linux is beta. Drafted 2026-12-29

## Dependencies

- Phase 1 comes first and needs issue 3's fix. Phase 2 comes before every story.
- User Story 1 needs only Phase 2.
- User Story 2 needs User Story 1's checking (T011) and dialog (T017).
- User Story 3 needs User Story 2's helper (T023 to T025).
- User Story 4 needs `update.sh` (T023) for its test request, and T044 and T045 need User Stories 2 and 3.
- User Stories 2, 3 and 4 go out in one release. Phase 7 is done for whatever goes out.

**Parallel**, once what it needs is there:

- T002 beside T003.
- In User Story 1, T008, T009 and T010 together. T015 beside T011 to T014.
- In User Story 2, the server (T022, T028) beside the helper (T021, T023 to T025).
- T037 beside T034 to T036. T046, T047 and T048 together.
- Changes to `update.sh`, `setup.sh`, `updates.py` and `Updates.svelte` go one at a time.

**Smallest useful version**: User Story 1, which can be a release of its own. It tells owners about the next one, which is the one
that needs setup run by hand.

**Order**: by phase. T043 can be done as early as Phase 1, and is worth it: if no Linux machine can run printshop here, the way
Linux is tried has to change.

## Phase 8: Convergence

- [x] T054 When installing is off, say in `web/src/shell/Updates.svelte` how to allow it (`UPDATES=1 ./setup.sh`), beside the commands, per US4/AC2 (missing)
- [x] T055 Offer a "Reload" button when the version has changed but a dialog is open or something is being typed; `web/src/store.svelte.ts` only waits, per plan: §6 and US2/AC5 (missing)
- [x] T056 Say to look at the computer when printshop has been away for 5 minutes during an update, per plan: §6 (missing)
- [x] T057 Keep the reason visible when an install is refused because its release was withdrawn: the dialog looks the releases up again and then hides it, since `progress.to` is no longer the newest, per spec edge case "A release was withdrawn" (partial)
- [x] T058 With a newer release, Settings shows neither when printshop last checked nor "Check now". The owner chose on 2026-12-29 to keep that, and FR-001 now says so
