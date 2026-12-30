# Feature Specification: The Server in Rust

**Feature Branch**: `rust`

**Created**: 2026-12-29

**Status**: Draft

**Summary**: Rebuilds the server in Rust with the same behavior, and corrects design decisions made before printshop grew.

## Clarifications

### Session 2026-12-29

- Q: Should the server push changes to the page instead of being asked every 5 seconds? → A: After the rewrite, with a
  spec of its own. Until then the page is the same for both servers.
- Q: When does the demo start using the server's real rules instead of its own copy? → A: After the rewrite. The rewrite
  keeps the rules separate, so that it can.
- Q: Where is the unfinished work kept? → A: On the `rust` branch, which is also pushed to GitHub. Releases don't come
  from it until it's finished.

## Words used here

- **Today's server**: the one written in Python, which every release so far has.
- **New server**: the one this builds, in Rust.
- **Comparison**: giving both servers the same made-up data, printer reports and requests, and checking that they answer
  and save the same.
- **Accepted difference**: a place where the new server does something else on purpose. Each is written down with its reason.
- **Rules**: what printshop decides, such as which of two weights to believe. Reading files and talking to a printer
  aren't rules.

## What is wrong today

- What a spool, a part or a printer consists of is written down only for the page. The server doesn't check it, so a
  mistake shows up while running, or not at all.
- Each private address that can be read has its own check that turns guests away. One that forgets it is open to guests.
- What happens when a printer is added, changed or removed is connected by hand while starting up, so it's hard to see,
  and easy to miss a part of.
- Many parts of the server take turns on the same data, each by its own care. Forgetting to can't be noticed by a test.
- The demo has its own copy of some rules, since it can't use the server's.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Nothing changes for the owner (Priority: P1)

The owner updates printshop as they always do. Their spools, parts, projects, printers, sign-ins and settings are all
there, and everything on the page works as it did.

**Why this priority**: it's the whole promise of the rewrite. A server that loses or changes something isn't worth having.

**Independent Test**: take made-up installations as several earlier releases left them, start the new server on each, and
go through every part of the page beside today's server.

**Acceptance Scenarios**:

1. **Given** an installation on the last release before this one, **When** it's updated from the page or with the usual
   commands, **Then** it starts with everything in place, and nobody has to sign in, set up a printer or enter an access
   code again.
2. **Given** either server, **When** the owner does anything the page offers, **Then** the result and the wording are the
   same, apart from accepted differences.
3. **Given** a data file with fields that printshop doesn't know, **When** the new server saves it, **Then** those fields
   are still there.
4. **Given** a data file that can't be read, **When** the new server starts, **Then** the file is kept aside, or for the
   filament library the server doesn't start, as today.
5. **Given** any supported printer model, **When** it's connected, **Then** the desk shows the same as with today's server.

---

### User Story 2 - Compare the two while building (Priority: P1)

At any time during the work, whoever builds it can see which parts of the new server are done and whether they agree with
today's. The owner can open both versions beside each other and try them.

**Why this priority**: small fixes for the quirks of real printers are spread through today's server. Comparing is how
none of them is lost, and it's useful from the first part that's finished.

**Independent Test**: change one rule in the new server on purpose, and check that the comparison names it.

**Acceptance Scenarios**:

1. **Given** the made-up reports that today's tests use, for every printer model, **When** both servers read them, **Then**
   what each one shows is compared, and every difference is listed.
2. **Given** the same made-up data and requests, **When** both servers answer as the owner, a guest and a stranger, **Then**
   the answers and the files they save are compared too.
3. **Given** a difference, **When** it isn't an accepted one, **Then** the comparison fails and says where it is.
4. **Given** the new server can run the page, **When** the owner opens `printshop-rust.local`, **Then** they see the page on
   the new server with made-up data and a made-up printer, while `printshop-dev.local` stays as it is.
5. **Given** part of the new server isn't built yet, **When** the page asks for it, **Then** it's refused and the comparison
   counts it as missing, so nothing looks finished that isn't.

---

### User Story 3 - Testers still get fixes (Priority: P1)

While the rewrite is under way, a tester reports a fault. It's fixed in today's server and released as usual.

**Why this priority**: the rewrite takes a while, and people use printshop meanwhile.

**Independent Test**: make a fix on `dev`, release it, and carry it over to `rust`.

**Acceptance Scenarios**:

1. **Given** the rewrite is unfinished, **When** a release is made, **Then** it's made from `dev` and has nothing of the new
   server in it.
2. **Given** a fix to today's server, **When** it's carried over, **Then** the test that proves it is part of the comparison,
   which fails until the new server has the fix too.
3. **Given** a fix to the page only, **When** it's carried over, **Then** nothing has to be done twice.

---

### User Story 4 - Go back if it's no good (Priority: P2)

An owner has updated to the new server and something is wrong. They go back to the release before it and carry on.

**Why this priority**: it makes the first release with the new server safe to try. It matters once there's one to release.

**Independent Test**: use the new server for a while on made-up data, change something of every kind, then start the last
release before it on the same data.

**Acceptance Scenarios**:

1. **Given** an installation that ran the new server, **When** the owner goes back to the release before it, **Then** it
   starts, and has what was changed in between.
2. **Given** the new server doesn't start after an update from the page, **When** the helper notices, **Then** it puts the
   version before back by itself, as it does today.

---

### User Story 5 - Private unless it says otherwise (Priority: P2)

Whoever adds something to the server has to say who may ask for it. If they don't, only the owner can.

**Why this priority**: today's checks are right, so nothing is exposed now. This keeps it so as printshop grows.

**Independent Test**: ask for everything the server answers, as the owner, a guest and a stranger, and compare with a
written list of who may.

**Acceptance Scenarios**:

1. **Given** something new that doesn't say who may ask for it, **When** a guest or a stranger does, **Then** they're refused.
2. **Given** the list of everything the server answers, **When** it's compared with the server, **Then** nothing is missing
   from either.
3. **Given** a guest, **When** they ask for anything, **Then** they get no secret project, cost or code, as today.

### Edge Cases

- The printer's certificate is one that stricter security software turns away. Printers that connect to today's server
  have to connect to the new one, without its saved fingerprint changing.
- The update is started by the helper of an earlier release, which knows nothing of the new server.
- The computer has another kind of processor than the one it was built on: both Apple's and Intel's kinds have to work.
- There's no ready-made copy to download for this computer, or the download fails.
- The power goes out while a file is being saved.
- Two devices change the same thing at the same moment, or a printer reports while the owner is saving.
- A printer sends something no version has seen before, or nonsense. The page stays up, as today.
- Data written by the earliest releases, from before there was more than one printer.
- Numbers and dates that the two servers would write differently in a file, such as 18 and 18.0.
- A fix to today's server lands in a part that's already finished in the new one.

## Requirements *(mandatory)*

### Functional Requirements

**The same printshop**

- **FR-001**: The new server MUST do everything today's server does, including making passkey links from the command line,
  reading orders, following printers and the Bambu account, checking for updates, and serving the page and files.
- **FR-002**: The page MUST work with either server without knowing which one it has.
- **FR-003**: Everything the server says to people MUST read the same as today.
- **FR-004**: Every difference in behavior MUST be an accepted difference, approved by the owner. A fault found in today's
  server is reported and fixed there, or accepted, but never quietly changed.

**Data**

- **FR-005**: The new server MUST use the data files that are there, in place. Data MUST stay in files the owner can read,
  back up and fix by hand.
- **FR-006**: Saving a file MUST keep fields the server doesn't know, and MUST never leave half a file.
- **FR-007**: The release before the new server MUST be able to use the data after the new server has run on it.
- **FR-008**: Passkeys, sessions, guest links, access codes and saved printer fingerprints MUST go on working.

**Safety**

- **FR-009**: Each thing the server answers MUST state who may ask for it: anyone, guests or the owner. Without that, it's
  the owner only.
- **FR-010**: The printer MUST only ever be asked for its status. The Bambu account MUST only be read, no more often than
  today.
- **FR-011**: A printer MUST be checked against its saved fingerprint before its access code is sent.
- **FR-012**: The containers MUST keep every restriction they have today.

**Design**

- **FR-013**: What each thing in printshop consists of MUST be written down once for the server, and checked when it's
  built. The page's description of the same things MUST be made from it or checked against it.
- **FR-014**: Rules MUST be separate from files, network and time, so that they can be tested alone and later used by the
  demo.
- **FR-015**: What follows from an event, such as a printer being removed, MUST be stated in one place that lists all of it.
- **FR-016**: Changing shared data without taking turns MUST be impossible, not only avoided.
- **FR-017**: Each package used MUST be listed with what it's for and why it isn't written here. Versions MUST be fixed, and
  known security problems in them MUST be checked for before a release.

**Building it**

- **FR-018**: The comparison MUST cover every printer model, everything the server answers, and every file it saves, and MUST
  use only made-up data.
- **FR-019**: The comparison MUST say how much of today's server is covered, and what isn't yet.
- **FR-020**: `printshop-rust.local` MUST be reachable only from the home network, and MUST NOT use the owner's data, printer
  or Bambu account.
- **FR-021**: Fixes on `dev` MUST be carried over to `rust` regularly. The owner's installation and the dev demo MUST NOT be
  affected by the rewrite.
- **FR-022**: No release may contain the new server until it's finished: the comparison passes in full, a real printer has
  been followed with it, and the owner has approved it.
- **FR-023**: The first release with it MUST install through the helper and the commands that owners already have.

### Not included

- The server pushing changes to the page. A spec of its own follows the rewrite.
- The demo using the server's rules. A spec of its own follows the rewrite.
- New features, and changes to how the page looks.
- A different way of storing data.
- Reading screenshots and PDFs by other means than today's.

### Key Entities

- **Comparison case**: made-up data to start from, what is said or asked, by whom, and what today's server made of it.
- **Accepted difference**: what differs, why, and that the owner approved it.
- **Answer list**: everything the server answers, and who may ask for each.
- **Package list**: each package, its purpose, and why it's needed.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Every comparison case gives the same result on both servers, apart from accepted differences.
- **SC-002**: Every behavior that today's server tests check is checked for the new server too.
- **SC-003**: Installations from at least three earlier releases, including the first, start with no data lost and nothing
  to enter again.
- **SC-004**: After a week of made-up use of the new server, the release before it starts on the same data with nothing
  missing.
- **SC-005**: Asked for as a guest and as a stranger, everything the server answers gives exactly what the answer list says.
- **SC-006**: The new server follows the owner's P2S for three days without a gap that today's server wouldn't have had.
- **SC-007**: The page shows its first data no later than with today's server, and the server uses no more memory.
- **SC-008**: An update from the page to the first release with the new server takes no longer than one between two earlier
  releases that downloads its containers.

## Assumptions

- "Same" is about what the page, the printer, the Bambu account and the files see. How the files are laid out inside, such
  as spacing, may differ as long as both servers read them.
- The owner doesn't have to do anything and the data still works with the version before, so by the project's rules it's a
  minor release. The owner can still choose a bigger number.
- Today's server stays on the `rust` branch until the new one is finished, since the comparison needs it. It's removed
  before the first release with the new one.
- Screenshots and PDFs of orders go on being read by the same outside programs, so the container doesn't get much smaller.
- Following the owner's P2S needs their approval at the time, since it's the live printer. Other models rest on made-up
  reports, and on testers.
- Work can start with following a printer, which has the most quirks and the most made-up reports to compare.

## Dependencies

- **The project's constitution** has to be amended, with the owner's approval, before code for this is committed.
  Principle IV names Python's standard library, and the workflow section doesn't know the `rust` branch.
- `PRINTSHOP.md` and `ARCHITECTURE.md` describe today's server, and change together with the first release of the new one.
