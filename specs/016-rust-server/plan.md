# Implementation Plan: The Server in Rust

**Branch**: `rust` | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

## Summary

The server is rebuilt in Rust beside today's, one area at a time, and compared with it all the way: first the rules, from recordings of
today's tests, then both servers running on the same made-up data. What printshop decides goes into a package that can't reach files,
the network or the clock. The program around it does the rest, with one lock and a list of who may ask for what. Data files,
addresses, scripts and the page stay as they are. Testers get it first, then everyone, as the next 1.x.

## Technical Context

**Language/Version**: Rust, edition 2024, in a fixed version of the official container. Nothing is installed on the Mac.

**Primary Dependencies**: 14 packages, 66 with what they bring. Each has its reason in [research.md](./research.md#4-the-other-packages).

**Storage**: the JSON files in `data/`, and `project.json` in projects, unchanged. See [data-model.md](./data-model.md).

**Testing**: `cargo test`, the recordings and the comparison in [contracts/comparison.md](./contracts/comparison.md), `clippy` with warnings as errors, and
the page's own checks.

**Target Platform**: Linux containers for Apple's and Intel's kinds of processors, on macOS and Linux as today.

**Project Type**: web service with a page. Only the service changes.

**Performance Goals**: no slower than today: 3 ms for the state and 9 ms for the projects, on the owner's Mac (SC-007).

**Constraints**: no more than 31 MB of memory in the same state. The containers' restrictions. Ready within 15 minutes when compiled on the
owner's computer (SC-009).

**Scale/Scope**: about 9,200 lines and about 68 routes to replace, 497 test cases to match, 7 printer models, one household.

## Constitution Check

*Checked before research and again after design. It passes since the amendment below, which the owner approved on 2026-12-30.*

| Principle | How |
|---|---|
| I. Files and history | Same files, unknown fields kept, saved in one step. Going back is compared too. A field of the wrong kind never stops the server or gets lost. |
| II. Read-only toward the printer | What can be sent is a closed list of four things: log in, subscribe, ask for the status, ping. The Bambu account is asked as often as today, in the trial too: only the owner's installation has it, not the copy beside it. |
| III. Closed by default | A route that doesn't say who may use it is the owner's. A guest's answer is a type of its own, so new data isn't in it by itself. Containers keep every restriction. |
| IV. Small and on the platform | Python's standard library is replaced by Rust and 14 packages, as amended. See Complexity Tracking. No framework, service or database is added, and data stays in files that can be fixed by hand. |
| V. Checked | Every area is compared with today's server before it counts as done. Tests use made-up data only. |
| VI. Calm and faithful | The page doesn't change. Wording is compared. |

### The amendment

Version 2.0.0 of the constitution, since it redefines a principle. It's made on `rust`, and reaches `dev` with the finished server.

> **IV.** The server is written in Rust. Each package it uses MUST be listed in `server/PACKAGES.md` with what it's for and why it isn't
> written here, have a fixed version, and be checked for known security problems before a release. Cryptography and the parsing of
> compressed files MUST come from packages. *(This replaces "The server uses Python's standard library, with `cryptography` for
> passkeys." The rest of the principle stays.)*
>
> **Development Workflow**, until the release for everyone: the server is rebuilt on the `rust` branch, which is pushed and never released
> to everyone. `dev` gets fixes and documents only, and is merged into `rust` after each. A fix to the server comes with a test
> that the comparison records. Server changes on `rust` are checked with `server/check.sh`.

## Design

### 1. Two packages of our own

`rules` has the types and everything printshop decides. `printshop` has the files, the network, the clock and the web server. `rules` may not use
them: the compiler sees that no package for it is there, `clippy` forbids what the standard library offers, and it's built for the
browser as a check.

### 2. One shared `Shop`

`Shop::apply(event, now)` changes what's shared and returns what to do next. It has one place for each event that lists all that follows,
which replaces the eleven callbacks that `server.py` connects by hand. There's one lock, around the `Shop`, and nothing slow happens while
it's held.

### 3. Routes and access

One table, with a path, a handler and who may ask. Handlers for the owner take an `Owner` value that only the sign-in check can make, so
one can't be called for a guest by mistake. See [contracts/http-routes.md](./contracts/http-routes.md).

### 4. Following a printer

A thread for each, as today. Reports are merged as they come, and read into types only to be shown or acted on, since firmware adds
fields at any time. The certificate is checked during the handshake, so nothing is sent to another device.

### 5. Around it

The container, commands and scripts are in [contracts/packaging.md](./contracts/packaging.md).

## Project Structure

### Documentation (this feature)

```text
specs/016-rust-server/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── http-routes.md
│   ├── comparison.md
│   └── packaging.md
└── tasks.md             # made by /speckit-tasks
```

### Source Code (repository root)

```text
server/                  # new
├── Cargo.toml, Cargo.lock, Dockerfile, PACKAGES.md
├── check.sh             # all checks, in the container of checks.Dockerfile
├── rules/               # what printshop decides
│   ├── src/             # json, time, models, catalog, printer/, tools, spools/, parts/, care/, orders/, projects/, usage, view/, shop
│   └── tests/           # recorded/ and what reads it
└── printshop/           # the program
    ├── src/             # main, config, files, web/, routes, sign_in, mqtt, follow, bambu, ideas, folder, threemf, order_text, updates
    └── tests/           # broken requests, a made-up printer over TLS, files and power cuts
compare/                 # new, until the release for everyone
├── record.py, run.py, trial.py, trial/, accepted.json
├── cases/, data/
└── stand_ins/           # printer, Bambu account, GitHub, helper
rust-site.sh, trial.sh   # new; trial.sh goes away with compare/

app/server.py, app/printshop/, tests/*.py   # today's server, unchanged; removed before the release for everyone
app/static/, app/dist/                      # stay
docker/                                     # removed with today's server
compose.yaml, setup.sh, passkey.sh, preview.sh, release.sh, .github/workflows/images.yml   # changed
web/                                        # only fixes that come from dev, and the check of types.ts
```

**Structure Decision**: `server/` beside `app/`, so both servers are there for as long as they're compared, and `dev` merges into `rust` without
conflicts. Color data is copied from `app/printshop/catalog.json` to `server/rules/`, and a check keeps the two alike
until today's server goes.

## Order of Work

Each step ends with its part of the comparison passing. The step after builds on it.

| # | Step | Shows that it works |
|---|---|---|
| 0 | Checks, container and packages set up | an empty server answers `/api/ping`, for both kinds of processors |
| 1 | Recordings from today's tests | they're made without changing today's server |
| 2 | **Following a printer**: MQTT, certificates, merging reports, what the desk shows | every recorded sequence, for all seven models |
| 3 | Files, spools, slots, matching with printer and cloud | recordings, and files written byte for byte alike |
| 4 | Web server, routes, access, sign-in | the page loads. Broken requests are refused. The answer list holds |
| 5 | **`printshop-rust.local`** | the owner opens it beside `printshop-dev.local` |
| 6 | Parts, upkeep, setup, several printers | the desk and the Equipment tab |
| 7 | Projects, saved copies, 3MF, print log, usage | the Projects tab |
| 8 | Orders, Bambu account, ideas, updates | nothing is missing from the comparison |
| 9 | Scripts, going back, updating from 1.0.0, 1.3.0 and 1.6.1 | an update and a way back on made-up installations |
| 10 | Trial in the owner's installation, when the owner says so | three days without a difference |
| 11 | Test release, then fixes | testers' reports are dealt with |
| 12 | Today's server and `compare/` removed, manual and architecture rewritten, release for everyone | the owner approves |

The code drafted before the spec covers part of step 2. It uses `ring`, doesn't handle version 1 certificates and doesn't build yet, so it's a
start and not a result.

## Risks

| Risk | What's done about it |
|---|---|
| A quirk of a printer is lost | recordings for all models, then testers |
| A real printer has a certificate that `rustls` refuses | our own check for version 1, and a look at the P2S's certificate early |
| The P2S doesn't take a second connection | tried first in step 10, and the owner decides again |
| Our web server mishandles a broken request | little is accepted, broken requests are tests, and Caddy is in front |
| Fixes on `dev` pile up | each is merged when it's made, and the comparison fails until Rust has it |
| Compiling is too much for a small computer | the ready-made container is the usual way. The notes say what compiling needs |
| It's never finished | `dev` stays complete and releasable the whole time |

## Decisions for the Owner

1. The amendment above: approved on 2026-12-30.
2. Reading the P2S's certificate once, a handshake without logging in: approved on 2026-12-30. It's done in step 2.
3. A damaged `settings.json` or `auth.json` is written over by today's server at the next change. Fixing that on
   `dev`, so that it's set aside, was approved on 2026-12-30. The new server does the same.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|---|---|---|
| Rust and 14 packages, 66 in all, in place of Python's standard library and one package | The owner chose Rust. Its standard library has no JSON, TLS, HTTP, dates, compression or patterns | Writing these ourselves is far more code, and dangerous for TLS and compressed files. Python with declared types would fix part of the design, but keeps the demo's second copy of the rules |
| Two servers and `compare/` in one branch for a while | Comparing them is how nothing is lost | Porting from reading alone would miss quirks that only today's code knows |
| Two packages of our own | The compiler keeps rules apart from files and network, and the demo needs them alone | One package relies on care, as today |
