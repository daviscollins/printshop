# Feature Specification: Updates From Within Printshop

**Feature Branch**: `012-in-app-updates`

**Created**: 2026-12-29

**Status**: Draft

**Input**: User description: "Printshop should be able to check for updates and install an update from within the app"

## Clarifications

### Session 2026-12-29

- Q: How much should printshop do by itself about updates? → A: Check once a day and say so quietly. Nothing is installed
  until the owner clicks. The daily check can be turned off.
- Q: Installing needs a small helper on the computer, outside printshop's container. Who gets it? → A: Setup asks once.
  Without it, the page still says when there's an update, and shows the commands to run.
- Q: Where should installing from the page work at first? → A: On Macs and Linux.
- Q: When a newer release is waiting, does Settings still show the last check and "Check now"? → A: No. It names the
  new release and offers "Update".

## Words used here

- **Release**: a version of printshop published for everyone, with a number such as 1.6.0 and notes saying what changed.
  Work in progress is not a release.
- **Big release**: one whose first number went up, such as 2.0.0. It needs the owner to do something, or saves data that
  the version before can't read.
- **Helper**: the small part that runs on the computer itself and installs a release when the owner asks. printshop's own
  container can't change its files or restart itself, on purpose, and that stays so.

## What is wrong today

- Nothing in printshop says which version it is, or that there's a newer one. The owner has to visit GitHub to find out.
- Updating means opening a terminal on the computer printshop runs on, finding the folder and running two commands.
- A release doesn't contain the finished page, so those two commands can leave the page out of date, or missing on a new
  installation ([issue 3](https://github.com/daviscollins/printshop/issues/3)).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Know when there's an update (Priority: P1)

The owner opens printshop and sees, without being interrupted, that a new release is out. They can read what's new, see
which version they have, and check again whenever they like.

**Why this priority**: it's useful even if nothing else is built, and for owners who don't want the helper it's the whole
feature.

**Independent Test**: with a made-up list of releases, run an older version, the newest one, and one that can't reach the
internet, and check what the page says in each case.

**Acceptance Scenarios**:

1. **Given** a newer release came out since yesterday, **When** the owner opens printshop, **Then** a small notice says so,
   without covering anything or needing an answer.
2. **Given** that notice, **When** the owner opens it, **Then** they see their version, the new one, and what's new.
3. **Given** the installation is three releases behind, **When** the owner reads what's new, **Then** the notes of all three
   are there, newest first.
4. **Given** the newest release is installed, **When** the owner clicks "Check for updates", **Then** the page says they're up
   to date, and when it last checked.
5. **Given** the check fails, **When** the owner asked for it, **Then** the page says it couldn't check. **When** it was the
   daily one, **Then** nothing interrupts them, and Settings shows when a check last worked,
   unless a newer release is already waiting.
6. **Given** the daily check is turned off, **When** days pass, **Then** printshop doesn't look for releases until the owner
   clicks "Check for updates".
7. **Given** a guest, **When** they open printshop, **Then** they see no version, notice or update control.

---

### User Story 2 - Install it from the page (Priority: P1)

The owner clicks to install the update. The page says what's happening, printshop restarts, and the page comes back as the
new version. No terminal, no password, and nothing to set up again.

**Why this priority**: it's what was asked for. It comes second only because it needs the first.

**Independent Test**: on an installation one release behind, with the helper, install from a phone. Check the version, the
data and the settings before and after.

**Acceptance Scenarios**:

1. **Given** an update and the helper, **When** the owner clicks install and confirms, **Then** the new version is installed
   and the page reloads as it by itself.
2. **Given** an update is being installed, **When** the owner looks at the page, **Then** it says which step it's at. While
   printshop restarts it says that too, and doesn't show errors.
3. **Given** an update is being installed, **When** the owner closes the page and comes back, **Then** it carried on, and the
   page shows how far it is or how it ended.
4. **Given** a print is running, **When** the owner is about to install, **Then** the page says that the print carries on, but
   that printshop won't follow it while it restarts. They can still install.
5. **Given** the update is done, **When** printshop is open on another device, **Then** that page moves to the new version too,
   without throwing away something half typed.
6. **Given** a big release, **When** the owner opens the update, **Then** the page says it needs a hand, and shows its notes and
   the commands to run in place of an install button.

---

### User Story 3 - A failed update leaves printshop working (Priority: P1)

Something goes wrong: the download breaks off, the disk is full, or the new version doesn't start. printshop goes back to
the version that worked and says what happened.

**Why this priority**: the owner may be far from the computer when they click. A page that can break itself and can't be
reached afterwards is worse than two commands. It ships together with the second story.

**Independent Test**: make each step fail in turn, including a release that doesn't start and a power cut halfway, and
check that the old version runs with its data intact.

**Acceptance Scenarios**:

1. **Given** the download fails, **When** the update ends, **Then** printshop never stopped, is still the old version, and the
   page says the download failed.
2. **Given** the new version doesn't start, **When** that's clear, **Then** the old version is started again without anyone
   doing anything, and the page says so.
3. **Given** the computer loses power during an update, **When** it's back on, **Then** printshop runs as either the old
   version or the new one, whole.
4. **Given** a failed update, **When** the owner wants to know why, **Then** the page gives the reason in plain words, and
   says how to try again and how to update by hand.

---

### User Story 4 - Choose whether the page may install (Priority: P2)

Setup asks once whether updates may be installed from the page. Whoever says no still hears about updates, and gets the
commands to copy.

**Why this priority**: it decides whether the page can change the software on the computer, so it's the owner's choice. It
ships with the second story, but matters less often than the update itself.

**Independent Test**: run setup answering yes, then no, then without anyone to answer, on a Mac and on Linux. Check each
time what the page offers and what's running on the computer.

**Acceptance Scenarios**:

1. **Given** a new installation, or an older one updated by hand to the first release with this, **When** setup runs, **Then**
   it asks once, saying in a sentence what the choice means.
2. **Given** the answer was no, or nobody could answer, **When** there's an update, **Then** the page shows the commands to
   run, ready to copy, and how to allow installing.
3. **Given** the answer was yes, **When** setup runs again and the owner chooses no, **Then** the helper is gone from the
   computer.
4. **Given** the helper was allowed but isn't running, **When** the owner tries to install, **Then** the page says so within
   10 seconds and shows the commands.

### Edge Cases

- The installation isn't on a release, such as one that follows work in progress: Settings says so, and which release it's
  closest to. Checking works, but installing isn't offered, since that could go backwards.
- Files of printshop itself were changed by hand: nothing is overwritten. The page says that's why it can't install, and
  names how to update by hand.
- The installed version is newer than the newest release: it counts as up to date.
- A release was withdrawn after it was announced: the notice goes away at the next check, and installing it fails with a
  reason.
- A newer release comes out between reading the notes and clicking install: the owner gets the one they read about, or is
  shown the new one first. Never one they weren't shown.
- The owner clicks twice, or on two devices: there's one update, and both pages show it.
- Drafts and trial releases on GitHub: ignored.
- A release without notes: the page says so, and it can still be installed.
- Notes with pictures, links or odd formatting: shown safely. Nothing in them can run in the page.
- A projects folder on a disk that isn't connected: the update stops before anything is changed, and says so.
- GitHub refuses because it was asked too often: checks wait longer, and the last known answer stays, with its date.
- The computer is asleep or offline at the time of the daily check: it's made when it's back.
- The demo: finds a made-up update when asked to check, plays a pretend installation, and contacts nobody.
- `preview.sh`, the second printshop for trying changes: says its version, and never offers to install.

## Requirements *(mandatory)*

### Functional Requirements

**Checking**

- **FR-001**: Settings MUST show the installed version. With no newer release waiting, it MUST also show when printshop
  last checked and a way to check now; with one, it names that release and offers "Update" in their place.
- **FR-002**: printshop MUST check for a new release once a day unless that's turned off in Settings. It's on at first.
- **FR-003**: A newer release MUST be noticeable to the owner without opening Settings, and MUST NOT open by itself, cover
  anything or move the page. Once the owner has looked at that release the notice MUST go, while Settings keeps saying it.
- **FR-004**: The owner MUST be able to read the notes of every release after theirs, in the page.
- **FR-005**: Only published releases of printshop's own project count. Which of two is newer MUST be told by version number,
  not by date.
- **FR-006**: A check MUST NOT send anything about the installation, its owner or its data. It MUST back off after failures.
- **FR-007**: A failed check MUST never be shown as "up to date".

**Installing**

- **FR-008**: With the helper, the owner MUST be able to install the newest release from the page in at most two clicks from
  its notes, including one to confirm.
- **FR-009**: Installing MUST NOT need a terminal, a password, an answer to a question or any other software on the computer
  than printshop already needs.
- **FR-010**: Nothing MUST ever be installed without the owner's click.
- **FR-011**: The page MUST show the steps of an update while it runs, on every device the owner has open, and how the last
  one ended.
- **FR-012**: Everything that can be done beforehand, such as downloading and preparing, MUST be done while the old version
  is still running.
- **FR-013**: Big releases MUST NOT be installed from the page. It shows their notes and the commands instead.
- **FR-014**: An update MUST leave the choices made in setup, the data folder and the projects folder as they were, apart from
  what a new version itself does with its data when it starts.
- **FR-015**: There MUST be at most one update at a time.
- **FR-016**: An update MUST include everything a release changes: the page, the server, the containers and their firewall, and
  the helper itself.

**When it goes wrong**

- **FR-017**: Before the new version first starts, the data files MUST be copied aside, as private as the originals. The
  copies of model files and the small pictures that printshop keeps don't need another.
- **FR-018**: If the new version doesn't answer within 2 minutes of being started, the version before MUST be put back by
  itself.
- **FR-019**: Going back MUST NOT undo changes made to the data since the update began. The copy is there for the owner, and
  is never put back by itself.
- **FR-020**: An update that's cut off at any point MUST end up as one whole version, never a mix, once the computer is
  running again.
- **FR-021**: If files of printshop were changed by hand, or it isn't on a release, an update MUST refuse before changing
  anything.

**Safety**

- **FR-022**: Only the owner may see versions and updates, check, install or change these settings. The same rules decide who
  the owner is as for everything else.
- **FR-023**: The page can only ask for the release that was shown. Neither it nor printshop's container may tell the helper
  what to download, from where, or what to run. The helper MUST look up the release itself and refuse anything else.
- **FR-024**: The helper MUST confirm that what it downloaded is complete and is what the project published, before using it.
- **FR-025**: printshop's containers MUST keep every restriction they have. They get no access to Docker, to their own files or
  to anything new on the home network.
- **FR-026**: The helper MUST run as the owner's own user, not as an administrator, and MUST NOT be reachable over the network.
- **FR-027**: Notes and reasons for a failure MUST NOT show secrets, and notes MUST NOT be able to run anything in the page.

**Setup and releases**

- **FR-028**: Setup MUST ask once whether updates may be installed from the page, on a Mac and on Linux, and keep the answer
  like its others. Without an answer it's no. The answer MUST be changeable by running setup again.
- **FR-029**: Saying no MUST remove the helper if it's there.
- **FR-030**: Without a helper, the page MUST show the exact commands for updating that installation, ready to copy.
- **FR-031**: Every release MUST contain the finished page, so that installing or updating by hand or from the page needs no
  building of it. This also settles issue 3.
- **FR-032**: Updating by hand MUST keep working as it does today.
- **FR-033**: The README and the manual MUST explain updating from the page, the helper, how to turn it off, and what a release
  must now contain.

### Key Entities

- **Installed version**: the release this installation is on, or that it isn't on one.
- **Release**: number, date, notes, and whether it's a big one compared with the installed version.
- **Check**: when it was last tried, when it last worked, and what it found.
- **Update**: from which version to which, the step it's at, and how it ended: installed, put back or refused, with a reason.
- **Permission to install**: yes or no, given in setup.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An owner whose printshop is running learns of a new release within 25 hours of its publication, the next time
  they open the page.
- **SC-002**: From the notice to the new version takes at most 3 clicks and no typing, on a phone as well as on a computer.
- **SC-003**: An ordinary update takes under 5 minutes, and printshop can't be reached for under 1 of them.
- **SC-004**: In a trial of every step failing in turn, printshop is back on a working version within 5 minutes each time,
  without anyone touching the computer, and no data is lost. After a power cut, the 5 minutes count from when the
  computer has started its containers again.
- **SC-005**: Spools, prints, projects, sign-ins, guests' links and settings are the same before and after an update.
- **SC-006**: A guest, and a stranger, are told nothing about versions or updates, and can start neither a check nor an
  update. (The page's code is public, so someone determined can compare it with the releases, as they can today.)
- **SC-007**: On a computer with only what the README asks for, both a new installation and an update give a working page.
- **SC-008**: The owner goes through the notice, the notes, an installation and a failed one on the demo, and says that each
  step is clear.

## Assumptions

- The first release with this still has to be installed by hand, once, by everyone. Its notes say so.
- "At home, everyone is the owner" also holds here: anyone on the home network can install an update, as they can already
  change everything else. They can only ever install an official release.
- Installing by itself, overnight for example, is out of scope. So are choosing an older release, going back after an update
  that worked, trial releases, and updating anything besides printshop, such as Docker or Caddy.
- Windows is out of scope. Setup doesn't run there today either.
- Linux starts as beta, as untried hardware does, because there's no Linux installation to try it on. It's tried on a
  made-up one, and the README asks owners to report.
- A release that isn't a big one can always be undone without converting data, because its data must still be readable by the
  version before. That's already the rule for version numbers. This feature depends on it being kept.
- The owner's own installation follows work in progress, so it says when there's a release but doesn't offer to install it.
  Trying this for real needs a separate installation that's on a release.
- The helper is something new to run on the computer, which the constitution asks to justify. The reason is that the
  containers must not be able to change themselves. The plan has to keep it as small as that job allows.
- Issue 3 is being settled separately: each release on `main` will contain the finished page. Installing from the page can't
  land before that has.
- How the notice, the notes and the steps look is settled with pictures on the demo, before anything lands.
