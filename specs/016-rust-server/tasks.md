---
description: "Tasks for rebuilding the server in Rust"
---

# Tasks: The Server in Rust

**Input**: the documents in `specs/016-rust-server/`

**Tests**: included, because the spec and the constitution require them. What today's tests check comes over as recordings and
comparison cases, so a task that carries something over is done when its recordings pass, not when it compiles.

**Where to work**: the `rust` worktree (`.claude/worktrees/rust`), on `rust`. Nothing is installed on the Mac: Rust runs in its container.
Today's server is only changed on `dev`, and reaches `rust` by merging. Only made-up data is used. What touches the owner's printer,
the live installation or a release says **Ask first**, and waits for a yes at that time.

**"Carry over"** means: the same behavior and the same wording as the Python file that's named, written the way Rust wants it, with rules in
`server/rules/` and files, network and clock in `server/printshop/`. An oddity is kept, or put to the owner (FR-004). It's never quietly
changed.

**Each task ends with** `server/check.sh` passing, and from T027 on also `compare/run.py --so-far`. Commit after each one.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: different files and no unfinished dependency, so it can be done alongside others
- **[Story]**: the user story in [spec.md](./spec.md). US1 and US2 come in two parts each, since the owner can only compare by eye once
  the desk works
- `rules/…` and `printshop/…` are short for `server/rules/src/…` and `server/printshop/src/…`

## Phase 1: Setup

- [X] T001 Move the draft in `server/src/` out of the way, to `server/draft/`, which git ignores, to be used from T029 on, and make `server/` a workspace of two packages: `server/Cargo.toml`, `server/rules/`, `server/printshop/`, `server/rustfmt.toml`, `server/.gitignore` (for `target/`). Edition 2024, unsafe code forbidden, a fixed Rust version, and the 14 packages of [research.md](./research.md#4-the-other-packages) with their versions, `jiff` in its 1.x. Commit `server/Cargo.lock`
- [X] T002 [P] Write `server/PACKAGES.md`: each package, what it's for, why it isn't written here, and which of ours uses it (FR-017)
- [X] T003 Forbid files, network, clock, threads and printing in `rules` with `server/rules/clippy.toml`, and check that each is noticed (FR-014)
- [X] T004 Write `server/check.sh`: in the Rust container, with downloads and builds kept in a Docker volume, run formatting, `clippy` with warnings as errors, all tests, `rules` for `wasm32-unknown-unknown`, `cargo audit`, and a check that `PACKAGES.md` and `Cargo.toml` list the same packages. Independent parts run at the same time. It ends with `all good`
- [X] T005 [P] Write `server/Dockerfile` as in [packaging.md](./contracts/packaging.md) and research.md section 9: compile in the official container, then Debian with Tesseract, `pdftotext`, `ca-certificates` and `tzdata`. Dependencies are a layer of their own, so changing our code doesn't compile them again
- [X] T006 [P] Run `server/check.sh` on GitHub for each push to `rust`, in `.github/workflows/server.yml`, on Intel's and Apple's kind of processor

**Done when**: an empty program builds for both kinds of processors, and `server/check.sh` says `all good`.

## Phase 2: Foundational

**Goal**: what everything else stands on. Every story needs it.

- [X] T007 [P] Reading JSON as today's server does, in `rules/json.rs`: known fields with types, unknown ones kept in their place, numbers as they were written, and a field of the wrong kind read as today and reported instead of refused (data-model.md, "For every file")
- [X] T008 [P] Ids, times and dates in `rules/ids.rs` and `rules/time.rs`: `PrinterId`, `SpoolId`, `PartId`, `SlotId` and `Time` as in data-model.md "Main types", with the small helpers of `app/printshop/common.py`, rounding halves to even
- [X] T009 Saving files in `printshop/files.rs`: the layout of today's, replaced in one step after it's safely on the disk (FR-005, FR-006), mode 0600 where data-model.md says so, damaged ones set aside under its name. Tests in `server/printshop/tests/files.rs` stop it at each point of a save, and compare what it writes with files that today's server wrote, byte for byte
- [X] T010 `Shop`, `Event` and `Effects` in `rules/shop.rs`, as in data-model.md "Events" and "What follows a change": one place for each event that lists all that follows, with the parts filled in by later tasks (FR-015)
- [X] T011 The one lock around `Shop` in `printshop/shared.rs`: the only way to the data, files saved before it's let go, and nothing slow while it's held (FR-016)
- [X] T012 [P] Settings from the environment in `printshop/config.rs`, with the names of `app/printshop/config.py` and its reading of values
- [X] T013 The web server in `printshop/web/`: a thread for each connection, limits on headers, body, time and connections, `HEAD`, `Range`, files and uploads without holding them in memory, and the headers of every answer from [http-routes.md](./contracts/http-routes.md)
- [X] T014 [P] Tests that send broken requests, in `server/printshop/tests/broken_requests.rs`: two lengths, a length with letters, `Transfer-Encoding`, two hosts, endless headers, a body that stops, silence, and too many connections. None is answered as if it were fine, and the server goes on
- [X] T015 `Visitor` in `printshop/access.rs`, as in data-model.md "Who is asking": host names, `Origin` and the `X-Printshop` header as in `app/printshop/web.py`, and an `Owner` value that only this check can make
- [X] T016 The table of routes in `printshop/routes.rs`: path, handler, who may ask. The owner only, if it doesn't say. Every path of http-routes.md is in it from the start, and one that isn't built answers 501 with "This part isn't built yet." (FR-009, US2 scenario 5)
- [X] T017 The program in `printshop/main.rs`: `serve`, `ping`, the page with its addresses, icons and files, and stopping when Docker asks. `passkey` and `projects` say that they aren't built

**Done when**: the container starts, `printshop ping` is happy, and the page's files load.

---

## Phase 3: User Story 2 - Compare the Two While Building, part 1 (P1)

**Goal**: any difference between the servers is found and named, from the first part that's finished.

**Independent test**: change one rule on purpose, and the comparison names the case and the place.

- [X] T018 [US2] Write `compare/record.py`: run today's tests, note what goes into and comes out of the functions in a list, and write `server/rules/tests/recorded/` in the form of [comparison.md](./contracts/comparison.md), with the commit and without repeats. Today's tests and server aren't changed for it
- [X] T019 [US2] Record the printer's reports from `tests/test_printer.py`, each sequence for all seven models: what's known after each, and what the desk shows
- [X] T020 [P] [US2] Read recordings in `server/rules/tests/recorded.rs`: one test for each kind, which names the case, the place and both values. A kind that isn't built is counted as missing
- [X] T021 [P] [US2] Made-up data to start from in `compare/data/`: a new installation, one as each of 1.0.0, 1.3.0 and 1.6.1 left it (made by running those releases), several printers, odd and damaged files, unknown fields, and letters from other languages
- [X] T022 [P] [US2] A made-up printer in `compare/stand_ins/printer.py`: MQTT over TLS with a given certificate, sending given reports, and noting everything it's sent
- [X] T023 [P] [US2] A made-up Bambu account, GitHub and update helper in `compare/stand_ins/`, noting each request and when it came
- [X] T024 [US2] Write `compare/run.py`: start both servers on copies of the same data, give both the same steps as the owner, a guest and a stranger, and compare answers with their wording, headers, files and what the stand-ins noted (FR-003, FR-018, SC-001). Ids, times and numbers count as the same as in comparison.md
- [X] T025 [US2] Accepted differences in `compare/accepted.json`, with the reason and the date of the owner's approval. One that matches nothing any more fails too. Start with those that comparison.md lists as found so far, and ask the owner about them
- [X] T026 [US2] List all of today's 497 tests in `compare/tests.json`, each with the recording, case or Rust test that takes its place, or `missing`. A test that's new on `dev` and not in the list fails (SC-002)
- [X] T027 [US2] The summary of tests, routes and files covered, and `--so-far` (FR-019)
- [X] T028 [US2] Check the comparison itself, in `compare/test_compare.py`: both sides being today's server gives no differences, and a changed number, wording, header, file and order of requests are each found

**Done when**: `compare/run.py --so-far` runs and says that nearly everything is missing.

---

## Phase 4: User Story 1 - Nothing Changes for the Owner, part 1: the Desk (P1) 🎯 First thing to see

**Goal**: the desk with its printer and spools, on the new server.

**Independent test**: every recorded sequence of reports passes for all seven models, and the desk's cases agree.

### Following a printer

- [X] T029 [P] [US1] Printer models in `rules/models.rs`: `Model`, `Nozzles` and `Ams` from data-model.md "Main types", carrying over `app/printshop/models.py`, checked against `web/src/lib/models.ts`
- [X] T030 [P] [US1] Bambu's colors in `rules/catalog.rs`, carrying over `app/printshop/catalog.py`. Its `catalog.json` is a copy in `server/rules/src/`, since the container is only built from `server/`. Until T100 `server/check.sh` compares it with `app/printshop/catalog.json`
- [X] T031 [US1] Merging reports into `Known` in `rules/printer/report.rs`, carrying over `merge_report` and what it uses in `app/printshop/printer.py`, with `within` leaving out both ends as it does today
- [X] T032 [US1] Tools on a rack in `rules/tools.rs`, carrying over `app/printshop/tools.py`
- [X] T033 [US1] What the desk shows of a printer in `rules/view/printer.rs`, with `Tray` from data-model.md: job, trays, AMS units, dryer, nozzles, tools and problems, carrying over the `view_…` functions of `app/printshop/printer.py`. T019's recordings pass for all models
- [X] T034 [P] [US1] MQTT in `printshop/mqtt.rs`, carrying over `app/printshop/mqtt.py`. What can be sent is a closed list: log in, subscribe, ask for the status, ping (FR-010). Tests feed it packets in pieces, too long and nonsense
- [X] T035 [US1] The certificate check in `printshop/certificate.rs`, as in research.md section 1: the saved fingerprint compared in the handshake, before the access code is sent (FR-011), our own signature check for version 1, and the reason for a refusal in the log. `server/printshop/tests/certificates.rs` tries every row of the table there
- [X] T036 [US1] Following in `printshop/follow.rs`: a thread for each printer, with the waits, reconnecting and problem texts of `Printer` in `app/printshop/printer.py` and of `app/printshop/printers.py`. Cases with T022's printer: a wrong code, another certificate, a dropped connection, silence, nonsense
- [X] T037 [US1] Read the certificate of the owner's P2S, which the owner approved on 2026-12-30 for one time: a handshake, without logging in or sending anything. Write down only its version, kind of key and signature in research.md

### Spools and slots

- [X] T038 [US1] Record spools, slots and matching with printer and cloud, from `tests/test_library.py` and `tests/test_spool_sync.py`
- [X] T039 [US1] Spools and slots in `rules/spools/`, with `SpoolState` from data-model.md, carrying over `app/printshop/library.py`: `library.json` with its daily backups, and no start with a damaged one
- [X] T040 [US1] Matching with the printer in `rules/spools/sync.rs`, carrying over `from_printer` and what it uses in `app/printshop/spool_sync.py`. Weights entered by hand survive
- [X] T041 [US1] Connections in `rules/printers.rs`: `printer.json` as in data-model.md, with the first printer at the top, `more` and `removed`, carrying over `PrinterFile` in `app/printshop/printers.py` and `migrate` in `app/printshop/setup_wizard.py`
- [X] T042 [P] [US1] Settings in `rules/settings.rs`, which phase 2 built as the first real part. What's left is their recordings: carrying over `app/printshop/settings.py`, with `settings.json` as in data-model.md, and recordings from `tests/test_settings.py`

### Answers

- [X] T043 [US1] `/api/state` for the owner in `rules/view/state.rs`, carrying over `app/printshop/state.py`, with parts that aren't built left empty, and `/api/catalog`
- [X] T044 [US1] The guests' `/api/state` as a type of its own, made from the owner's in `rules/view/guest.rs`, so that a new field is missing from it until someone adds it
- [X] T045 [US1] Passkeys, sessions and guest links in `printshop/sign_in.rs`, carrying over `app/printshop/auth.py`: `auth.json` read each time, `invite.json`, the same cookie, P-256, Ed25519 and RSA, and `printshop passkey [reset]` (FR-008). Recordings from `tests/test_auth.py`, and tests in `server/printshop/tests/sign_in.rs` use keys that today's server saved
- [X] T046 [US1] The desk's `POST` routes: `/api/spool`, `spool/finish`, `spool/reopen`, `use`, `delete`, `slot`, `restore`, `low` and `settings`, and those for signing in and guests
- [X] T047 [US1] Cases for all of it in `compare/cases/desk/`, with what `tests/test_web.py` asks: every route here, as each visitor, with every refusal, and two devices changing the same spool at once

**Done when**: the desk's cases agree, and the recordings of printers and spools pass.

---

## Phase 5: User Story 2 - Compare the Two While Building, part 2: `printshop-rust.local` (P1)

**Goal**: the owner opens both versions beside each other.

**Independent test**: `https://printshop-rust.local` shows the desk with a printer that moves, and `https://printshop-dev.local` is as it was.

- [X] T048 [US2] A made-up household in `compare/site/`: spools, parts, projects, and a day of printing that T022's printer plays over and over
- [X] T049 [US2] Write `rust-site.sh` after `dev-site.sh`, as in [packaging.md](./contracts/packaging.md): the container `printshop-rust` on 127.0.0.1:8094 with no way to the internet, a certificate of its own, a block in the Caddyfile for the home network only (FR-021, backed up and checked before it's loaded), the Bonjour name, and `rust-site.sh remove`
- [X] T050 [US2] Read `~/Server/homeserver/HOMESERVER.md`, run `./rust-site.sh`, and add the address and port to that guide. Check that `printshop.local` and `printshop-dev.local` still answer
- [X] T051 [US2] Go through the desk on both in a browser, on a computer and a phone's size, compare pictures, then show the owner (US2 scenario 4). Gone through with the made-up household before the release; the owner used it for two days in the trial

**Done when**: the owner has opened it.

---

## Phase 6: User Story 3 - Testers Still Get Fixes (P1)

**Goal**: a fix on `dev` is released as always, and can't be forgotten on `rust`.

**Independent test**: carry a fix over, and the comparison fails until the new server has it.

- [X] T052 [US3] Add `compare/behind.sh`: lists commits on `dev` that `rust` doesn't have, and says when recordings are older than today's server on this branch. `server/check.sh` runs it and warns
- [X] T053 [US3] Fix on `dev`, in its own worktree: a damaged `settings.json` or `auth.json` is set aside like the other files before it's written again, in `app/printshop/settings.py` and `auth.py`, with tests in `tests/test_settings.py` and `test_auth.py`. The owner approved it on 2026-12-30. It can be done at any time, and goes out with the next release of `dev`
- [X] T054 [US3] Carry T053 over as the first real fix: after merging, the comparison fails until it's in Rust (US3 scenario 2). Then rehearse one to the page only, on a throwaway branch, which needs nothing (US3 scenario 3)
- [X] T055 [P] [US3] Check in a throwaway clone that `release.sh` makes a release from `dev` with nothing in it from `rust` (FR-022, US3 scenario 1)
- [X] T056 [P] [US3] Write down in `PRINTSHOP.md`, on `rust`, how a fix is carried over: merge, record, port, check

**Every time after this**: `dev` is merged into `rust` as soon as a fix lands there.

---

## Phase 7: User Story 1 - Nothing Changes for the Owner, part 2: Everything Else (P1)

**Goal**: nothing is missing from the comparison.

**Independent test**: `compare/run.py` passes without `--so-far`, apart from the scripts of phase 9.

### Equipment and setup

- [X] T057 [US1] Record parts, tools as parts, upkeep and setup, from `tests/test_library.py`, `test_tool_items.py`, `test_maintenance.py`, `test_printers.py` and `test_setup.py`
- [X] T058 [US1] Parts in `rules/parts/`, carrying over `app/printshop/accessories.py` and `in_use.py`
- [X] T059 [US1] Tools as parts in `rules/parts/tools.rs`, carrying over `app/printshop/tool_items.py`
- [X] T060 [P] [US1] Upkeep, counters and hours in `rules/care/`, carrying over `app/printshop/maintenance.py`: `care.json`, `history.json`, and hours read from a printer's screen
- [X] T061 [US1] Setup in `rules/setup.rs` and `printshop/setup.rs`, carrying over `app/printshop/setup_wizard.py`: only addresses at home, the fingerprint saved at the first connection, several printers
- [X] T062 [US1] Fill in every printer event of data-model.md "Events" in `rules/shop.rs`: connected, changed, corrected, AMS picked, removed, came back, reported. One test for each, against what `app/server.py` connects by hand
- [X] T063 [US1] Routes for parts, upkeep and printers, with their part of `/api/state` for the owner and guests, and cases in `compare/cases/equipment/`

### Projects

- [X] T064 [US1] Record projects, names, copies, prints and usage, from `tests/test_projects.py`, `test_models.py` and `test_usage.py`
- [X] T065 [P] [US1] Names of models in `rules/projects/names.rs`, carrying over `app/printshop/model_names.py`
- [X] T066 [P] [US1] Reading 3MF files in `printshop/threemf.rs`, carrying over `app/printshop/threemf.py`, with limits on how much is unpacked. Tests with files that are damaged, or far bigger inside than out
- [X] T067 [US1] The projects folder in `printshop/folder.rs`, carrying over `app/printshop/project_folder.py`: `project.json` is the only file it ever writes over, a path can't lead out of the folder, and names are free of case and accent trouble
- [X] T068 [US1] Saved copies and small pictures in `printshop/saves.rs` and `printshop/pictures.rs`, carrying over `app/printshop/saves.py` and `pictures.py`: `saves.json`, `models.json`, `thumbs/`, `photos/`
- [X] T069 [US1] The print log in `rules/print_log.rs`, carrying over `app/printshop/print_log.py`: `prints.json`, and matching a print with its file
- [X] T070 [US1] Projects in `rules/projects/` and `printshop/projects.rs`, carrying over `app/printshop/projects.py`: watching the folder without holding the lock, `favorites.json`, drawers, and notes that follow renamed files
- [X] T071 [US1] What the page shows of projects in `rules/view/projects.rs`, for the owner and as a guest's own type, carrying over `app/printshop/project_view.py`, with the same `rev`
- [X] T072 [P] [US1] Usage in `rules/usage.rs`, for the owner and guests, carrying over `app/printshop/usage.py`
- [X] T073 [US1] Routes for projects, files, pictures, links and usage, with `printshop projects`, and cases in `compare/cases/projects/`: uploads, parts of a file, links that ran out, secret projects as a guest

### Orders, the Bambu account and updates

- [X] T074 [US1] Record orders, the account, ideas and updates, from `tests/test_orders.py`, `test_bambu.py`, `test_ideas.py` and `test_updates.py`
- [X] T075 [P] [US1] Reading orders in `rules/orders/`, carrying over `app/printshop/orders.py`, `order_lines.py` and `order_parts.py`
- [X] T076 [P] [US1] Getting text out of files in `printshop/order_text.rs`, carrying over `app/printshop/order_text.py`: Tesseract and `pdftotext` run with the same limits, emails and web pages
- [X] T077 [US1] Adding an order in `rules/orders/import.rs`, carrying over `app/printshop/order_import.py`, with its routes and cases in `compare/cases/orders/`: a made-up screenshot, email, PDF and pasted text
- [X] T078 [US1] The Bambu account in `printshop/bambu.rs`, carrying over `app/printshop/bambu.py`: `bambu.json`, signing in with a code, and the same waits after failures. A case with T023's account checks that it's asked no more often, and nothing but signing in is sent (FR-010)
- [X] T079 [US1] Spools and past prints from the account, in `rules/spools/sync.rs` and `rules/care/`, carrying over `from_cloud` in `app/printshop/spool_sync.py` and `parse_task` in `maintenance.py`
- [X] T080 [US1] Ideas in `rules/ideas.rs` and `printshop/ideas.rs`, carrying over `app/printshop/ideas.py`, with `ideas.json`
- [X] T081 [US1] Looking for updates and asking the helper for one, in `rules/updates.rs` and `printshop/updates.rs`, carrying over `app/printshop/updates.py`: `updates.json`, its request and status files, and pre-releases never offered

### All of it

- [X] T082 [US1] Compare what the server answers with `web/src/types.ts`, in `web/src/types.check.ts` made by `compare/run.py`, with `npm run check`. What's wrong in `types.ts` is fixed on `dev` (FR-013)
- [X] T083 [US1] Nothing is `missing` in `compare/tests.json` or the summary (FR-001). Show the owner every difference that's left, to accept or not
- [X] T084 [US1] Speed and memory with the same made-up data beside today's server, in `compare/measure.py`, over some minutes and with a printer reporting (SC-007). Write the numbers in research.md
- [X] T085 [US1] Go through every part of the page on `printshop-rust.local` and today's server in a browser, with the same built page (FR-002), then ask the owner to try it. The same

**Done when**: the comparison passes in full.

---

## Phase 8: User Story 5 - Private Unless It Says Otherwise (P2)

**Goal**: nobody can open something to guests by forgetting to say so.

**Independent test**: ask for everything as the owner, a guest and a stranger, and get exactly what the list says.

- [X] T086 [US5] Test in `server/printshop/tests/answer_list.rs` that [http-routes.md](./contracts/http-routes.md) and the table of routes have the same paths, methods and visitors (US5 scenario 2)
- [X] T087 [US5] Ask for every route as each visitor in the running container, at home and at the public address, and compare with the list (SC-005). A made-up route that says nothing is refused (US5 scenario 1)
- [X] T088 [P] [US5] Search all answers to a guest and a stranger for marked secrets in the made-up data: access codes, serials, prices, tokens, secret projects (US5 scenario 3)
- [X] T089 [US5] Have the changes reviewed for security: web server, sign-in, certificates, files, uploads and unpacking. Each finding is fixed with a test. What was found is in [security-review.md](./security-review.md)

---

## Phase 9: User Story 4 - Go Back if It's No Good (P2)

**Goal**: updating and going back work with the helpers that owners already have.

**Independent test**: use the new server on made-up data, change something of every kind, and start 1.6.1 on the result.

**All of it runs in copies**, with containers and a project name of their own. `setup.sh` and `update.sh` are never run in the owner's
folder.

- [X] T090 [US4] Point `compose.yaml` at `server/`, with the new command and health check and every restriction as it was (FR-012), and change `setup.sh`, `passkey.sh` and `preview.sh` as in [packaging.md](./contracts/packaging.md). Bring `tests/update_helper.sh` in line
- [X] T091 [US4] Going back in `compare/run.py`: the new server makes a week of made-up changes, then the last version of the earlier server starts on the result and is compared with one that made them itself (FR-007, SC-004)
- [X] T092 [US4] Write `compare/update.sh`: install 1.0.0, 1.3.0 and 1.6.2, add something of every kind, update as each release does it, look for it all, go back and look again (SC-003). For 1.6.2 also through its own helper, with a new server that doesn't start, which the helper has to undo (US4 scenarios 1 and 2)
- [X] T093 [US4] Publish the containers in `.github/workflows/images.yml` on a machine of each kind and join them. `latest` moves only for tags such as `v1.7.0`
- [X] T094 [US4] Add `--test` to `release.sh`, as in packaging.md: a tag such as `v1.7.0-test.1` and a pre-release, with `main` left alone. Try it in a throwaway clone, and check that 1.6.2 doesn't offer it (US4 scenario 3)
- [X] T095 [US4] Measure installing without the ready-made container on the owner's Mac, from nothing (FR-026, SC-009: 15 minutes), and with it (SC-008)

---

## Phase 10: Trial, Test Release and Release

- [X] T096 Write `trial.sh` with `start`, `compare`, `stop` and `undo`, and `compare/trial.py`, as in packaging.md and FR-020. Try it with T022's printer in `compare/trial/test.sh`: the server on a copy can't write to the original data and projects, a printer that takes only one connection or a server that doesn't start leaves everything as it was, and `stop` leaves nothing
- [X] T097 **Ask first**: give the owner's installation the new server for three days, with today's beside it, and at least one whole print on the P2S (SC-006). First see whether the P2S takes a second connection without dropping the first. If not, nothing is switched, and the owner decides again. Add `printshop-python.local` and its port to `HOMESERVER.md`, and take them out afterwards. Ended after 53 hours instead of three days, since the owner was satisfied: no crashes, the same 36 prints, the same spools
- [X] T098 Write the notes for testers in `specs/016-rust-server/test-release-notes.md`: how to install, how to go back, what to report, what a small computer needs to compile it, and which models nobody has tried
- [X] T099 **Ask first**: make the test release, and check that an empty computer downloads its container without compiling. Fix or have accepted what testers report, with a new test release if needed (FR-024). Skipped: the owner chose to release to everyone without one
- [X] T100 Remove today's server: `app/server.py`, `app/printshop/` (with the comparison of the two `catalog.json`), `tests/*.py`, `docker/`, `compare/`, `rust-site.sh` and `trial.sh`. The recordings, and the requests and answers of the comparison, stay as tests in `server/`. `printshop-rust.local` is taken down, and `HOMESERVER.md` updated. Done differently: `compare/` stays, and gets today's server from the history (`PYTHON_COMMIT` in `compare/container.py`), so that no check is lost
- [X] T101 Rewrite what's about the server in `PRINTSHOP.md`, `ARCHITECTURE.md` and `README.md`, and take the rules that were only for the rewrite out of `.specify/memory/constitution.md`, with the owner's approval
- [X] T102 Run all checks and [quickstart.md](./quickstart.md) once more on the finished state, with T092's updates from the three earlier releases
- [X] T103 **Ask first**: merge `rust` into `dev`, and release it to everyone as the next 1.x, with notes on GitHub (FR-023, FR-025). Released as 1.7.0

---

## Dependencies

```text
Setup → Foundational → Comparison (US2) → Desk (US1) → printshop-rust.local (US2) ─┬→ Everything else (US1) → US5 → US4 → Release
                                                                                  └→ Fixes (US3), then with every fix
```

- **US2 comes first**, though US1 has the same priority: it's how US1 is known to be right.
- **US5** is built in from T015, T016 and T044 on. Its phase proves it, once every route exists.
- **US4** needs the whole server. T093 and T094 can be done any time after T005.
- **T037 is approved for one connection**, and holds nothing up. T053 can be done at any time. Everything that says **Ask first** is one question each.
- In phase 7 the three areas follow each other, except that T075 and T076 only need phase 3. T079 needs T060, and T080 needs T070.

## Done at the Same Time

| Phase | Together |
|---|---|
| 1 | T002, T005 and T006, after T001 |
| 2 | T007, T008 and T012. T014 beside T015, after T013 |
| 3 | T020 to T023, after T018 |
| 4 | T029, T030, T034 and T042 |
| 6 | T055 and T056, beside T053 |
| 7 | T060 beside T058. T065, T066 and T072. T075 and T076 |
| 8 | T088 beside T087 |

## Order of Delivery

1. **First thing to see**: phases 1 to 5. The desk runs on the new server at `printshop-rust.local`, beside the dev demo, and every
   difference is known. That's the point to look at it and decide whether it's going the right way.
2. **Finished server**: phases 6 to 8, one area of the page at a time. Each shows up on `printshop-rust.local` when its cases agree.
3. **Safe to hand out**: phase 9.
4. **Released**: phase 10, with a yes from the owner at each step that says so.

`dev` can be released at any point in between.
