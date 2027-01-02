# Feature Specification: printshop as a Mac App

**Feature Branch**: `017-mac-app`

**Created**: 2026-12-30

**Status**: Draft. The first round, the helper and its installer, is being worked out. The server without containers comes later.

**Summary**: One Mac installer for printshop without containers, for a small helper that opens project files in Bambu Studio,
or for both, and an uninstall that leaves nothing behind.

## Clarifications

### Session 2026-12-30

- Q: Can "Open copy in Bambu Studio" open the file in the project's folder instead? → A: Only with something installed on that
  Mac. Bambu Studio's own link always downloads a copy ([research.md](./research.md), section 1).
- Q: How does the helper get onto a Mac that doesn't run printshop? → A: With the same installer, which offers the helper by
  itself.
- Q: Is this one feature or several? → A: One spec for the installer, printshop without containers and the helper. Each story
  can still be built and released by itself.
- Q: How important is removing it? → A: As important as installing it. Everything that's added can be removed, easily and
  completely.
- Q: Is a paid Apple Developer account used? → A: Not at first. The installer is one command to paste into Terminal. An account
  is considered again if the server is ever offered as an ordinary Mac app to everyone.
- Q: When is it built? → A: After the Rust server is released, since it depends on the server being one finished program.

### Session 2027-01-01

- Q: What is built first? → A: Only the helper and an installer for it. The server without containers, and moving to it, wait.
- Q: What happens when the owner opens the helper, and where is it uninstalled? → A: It shows a small window with the projects
  folder and an Uninstall button.
- Q: How much does uninstalling the helper say? → A: One short line, that the project files stay. Other browsers and Macs
  aren't listed (an exception to FR-003 and FR-007 for the helper).
- Q: Where is the helper installed? → A: In the Mac's Applications folder. An account that isn't an administrator's gets the
  one in its home folder, so that no password is asked for.
- Q: How does a browser start opening the project's own file? → A: By itself, without a setting to find. A page can't ask whether
  an app is installed, so the helper tells it: installing ends by opening printshop, which remembers, and uninstalling tells it
  too. Other browsers on that Mac are told from a button in the helper's window.

## First round

- **In**: story 1 for the helper, story 2, and story 3 for just the helper. FR-001 to FR-007, FR-009 to FR-025 and FR-033 to
  FR-035, as far as they're about the helper. SC-001 to SC-003, SC-005, SC-006 and SC-008.
- **Later**: stories 4 and 5, the server parts of the others, FR-008, FR-026 to FR-032, and the constitution amendment. The two
  open questions below are about the server, so they wait too.

## Words used here

- **Server**: the part of printshop that keeps the library, follows the printers and serves the page. One computer runs it.
- **Helper**: a small app that opens a project's own file in Bambu Studio when the page asks. Each Mac it's wanted on has
  its own. It isn't the script that installs updates, which [spec 012](../012-in-app-updates/spec.md) also calls a helper.
- **Without containers**: the server runs on the Mac as an ordinary program, with no Docker or OrbStack.
- **Projects folder**: the owner's folder of models, "3D Prints" in iCloud Drive unless they chose another.
- **Library**: what printshop itself saves: spools, prints, printers, settings, sign-ins and earlier saves of models.
- **Trace**: anything that installing or using printshop puts on a Mac outside the projects folder.

## What is wrong today

- Opening a model from the page downloads another copy. Saving in Bambu Studio then changes that copy, not the project's file,
  and copies pile up in the download folder.
- Installing on a Mac takes Docker, Homebrew, Caddy, a terminal and a Mac password, before printshop itself.
- There's no way to uninstall. Setup adds things in at least six places ([research.md](./research.md), section 2), and neither
  the README nor the manual says how to take them away.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Remove it and be done (Priority: P1)

The owner no longer wants printshop, or the helper, on a Mac. They uninstall it in one step. They see what goes and what
stays, and afterwards the Mac is as if it had never been there.

**Why this priority**: it decides how everything else may be built, so it can't be added at the end. Nothing in this spec is
finished until it can be removed.

**Independent Test**: list every file, running program and setting on a clean Mac. Install, use everything, update,
uninstall, and compare.

**Acceptance Scenarios**:

1. **Given** the server, the helper or both are installed, **When** the owner uninstalls, **Then** every trace is gone, except
   what they were told would stay.
2. **Given** the owner uninstalls the server, **When** they're asked about the library, **Then** keeping it is the default, they're
   told where it stays, and it's deleted only if they say so.
3. **Given** any choice, **When** uninstalling is done, **Then** nothing in the projects folder has changed.
4. **Given** the owner only drags the app to the Trash, **When** the Mac restarts, **Then** nothing of printshop runs, and at most
   the library is left, in one folder with printshop's name.
5. **Given** something can't be removed from here, such as a helper on another Mac, **When** uninstalling ends, **Then** it's named,
   with how to remove it.
6. **Given** uninstalling was interrupted, **When** it's run again, **Then** it finishes.
7. **Given** other software that printshop used, such as Caddy or OrbStack, **When** printshop is uninstalled, **Then** that software
   and its other settings are untouched.

---

### User Story 2 - Open the project's own file (Priority: P1)

The owner clicks "Open in Bambu Studio" on a model. The file in the project's folder opens. They change it and save, and
printshop shows the new version. No copy appears anywhere.

**Why this priority**: it's what started this, it's useful every day, and it works with either kind of server.

**Independent Test**: on a Mac with the helper, open a model from the page, save a change in Bambu Studio, and check that the
project's file changed, printshop shows it, and the download folder is as it was.

**Acceptance Scenarios**:

1. **Given** this browser has been told of the helper, **When** the owner clicks the button, **Then** the project's own file
   opens in Bambu Studio.
2. **Given** that file, **When** the owner saves it, **Then** printshop shows the new version, and the one before is among its earlier
   saves, within the limits those have today.
3. **Given** a browser that hasn't been told of the helper, **When** the owner looks at a model, **Then** the button opens a copy, as
   today.
4. **Given** the helper was removed without this browser being told, **When** the button does nothing, **Then** the owner can
   still open a copy or download from the same place, and have the browser forget the helper.
5. **Given** the file was moved, or is still in iCloud, **When** the helper is asked for it, **Then** it says so in plain words, or
   waits for the download. It never opens a different file.
6. **Given** any website asks the helper for something, **When** it isn't a model inside the projects folder, **Then** the helper
   refuses.

---

### User Story 3 - One installer, two choices (Priority: P2)

The owner pastes one command, and the installer asks what they want. On the Mac that's always on, they choose the server and the helper. On a laptop, they choose
just the helper, and are done in a minute.

**Why this priority**: it makes the other parts easy to get. The helper could be tried without it.

**Independent Test**: on two clean Macs, install the server and helper on one and just the helper on the other, and open
the same model from both.

**Acceptance Scenarios**:

1. **Given** a Mac without Docker, Homebrew or Caddy, **When** the owner chooses just the helper, **Then** none of them is asked for,
   and the network settings aren't touched.
2. **Given** either choice, **When** the owner is about to install, **Then** they see what will be added and where, before it is.
3. **Given** the projects folder is in iCloud Drive under its usual name, **When** the helper is installed, **Then** it's found by
   itself. **Otherwise** the owner is asked for it once.
4. **Given** something is already installed, **When** the installer is run again, **Then** it offers to add the other part, update,
   repair or uninstall.
5. **Given** the installer is stopped halfway, **When** the owner looks at the Mac, **Then** it's either installed or as it was.

---

### User Story 4 - The server without containers (Priority: P2)

Someone with a Mac and a Bambu printer wants printshop, and doesn't want Docker. They paste one command, open the page, and set
up their printer.

**Why this priority**: it's the largest part and removes the biggest obstacle for new owners. The helper doesn't need it.

**Independent Test**: on a clean Mac, install the server, connect a made-up printer, and go through every part of the page
beside a server in containers with the same data.

**Acceptance Scenarios**:

1. **Given** a Mac with none of today's requirements, **When** the server is installed, **Then** the page opens on that Mac and on the
   other devices at home, at a name that's easy to remember.
2. **Given** the same data, **When** the page is used with either kind of server, **Then** it does and says the same, apart from
   differences the owner approved.
3. **Given** the Mac restarts, **When** the owner logs in, **Then** printshop is running again.
4. **Given** the server runs without containers, **When** something in it goes wrong or is attacked, **Then** what it can reach on the
   Mac and at home is limited as far as macOS allows, and the README says how that compares with containers.
5. **Given** a new release, **When** the owner installs it from the page, **Then** it works, and goes back by itself if the new version
   doesn't start, as [spec 012](../012-in-app-updates/spec.md) promises.

---

### User Story 5 - Move from one kind to the other (Priority: P3)

An owner who has printshop in containers moves to the version without them, or back, and keeps everything.

**Why this priority**: today's owners already have something that works. It matters once the version without containers is
trusted.

**Independent Test**: move a made-up installation both ways and compare the library before and after.

**Acceptance Scenarios**:

1. **Given** an installation in containers, **When** the owner moves, **Then** spools, prints, projects, printers, sign-ins, guest links
   and settings are all there, and nobody signs in or enters an access code again.
2. **Given** a move, **When** it's done, **Then** only one server is running, and the other one's traces can be removed as in story 1.
3. **Given** a move that fails, **When** it ends, **Then** the old installation runs as before.

### Edge Cases

- Uninstalling while a print is being followed, an update is being installed, or a file is being saved.
- Uninstalling an installation made by an early release, whose traces have other names.
- A line or block that setup added was changed by hand since: it's shown, and left for the owner to decide.
- printshop's own folder has files the owner put there: they're named and kept.
- The helper is on a Mac whose projects folder has another name or place, is on a disk that isn't connected, or belongs to
  another Apple account.
- A project or file name with spaces, accents, emoji or slashes in odd places.
- A link that tries to leave the projects folder, by its path or through a link in the file system.
- Bambu Studio isn't installed, is already open with unsaved changes, or is a different version than expected.
- The same model is open in Bambu Studio on two Macs.
- A file that's too large for printshop to keep earlier saves of: saving over it can't be undone.
- Both kinds of server are started on the same Mac, or on the same data.
- macOS asks for permission to reach the projects folder or the home network, and the owner says no.
- The Mac has an Intel processor, or an older macOS.
- An update makes macOS see the server as a new app, so it asks again for permission to reach the projects folder or the home
  network, while the owner may be far from the Mac.
- Someone downloads the app with a browser instead of using the command, and macOS refuses to open it.
- The demo and guests: neither shows anything of the helper.

## Requirements *(mandatory)*

### Functional Requirements

**Removing**

- **FR-001**: There MUST be one obvious way to uninstall, found where the owner would look for it, for the server, the helper or
  both. It MUST NOT need instructions from a website, or finding files by hand.
- **FR-002**: Uninstalling MUST remove every trace, including settings, logs, caches, backups, things that start by themselves,
  containers and their images, and anything added to files that belong to other software.
- **FR-003**: Before anything is removed, the owner MUST see what goes and what stays.
- **FR-004**: The library MUST be kept unless the owner says to delete it. Deleting it MUST be a separate choice, never the default.
- **FR-005**: Uninstalling MUST NOT change anything in the projects folder, including the notes printshop keeps there. It says that
  those stay.
- **FR-006**: Software that printshop needs but didn't install itself MUST be left alone. If the installer did install some, it MUST
  offer to remove it.
- **FR-007**: What can't be removed from this Mac MUST be named at the end, with how to remove it: helpers on other Macs, passkeys, and
  certificates that other devices were told to trust.
- **FR-008**: This MUST also work for installations in containers, including those set up by earlier releases.

**Leaving few traces**

- **FR-009**: Without containers, everything printshop adds MUST be in at most two places: the app, and one folder with its name for
  the library. An exception MUST be named in the plan with its reason, and approved by the owner.
- **FR-010**: The helper MUST be a single app, with nothing beside it.
- **FR-011**: printshop MUST NOT change files that belong to macOS or other software when there's another way.
- **FR-012**: Every release MUST have a complete list of its traces. A check MUST install, use and uninstall it, and fail if
  anything is left that isn't on the list of what stays.

**The helper**

- **FR-013**: The helper MUST open only `.3mf` files inside the projects folder chosen on that Mac, and only in Bambu Studio. It MUST
  NOT follow links out of it.
- **FR-014**: The helper MUST NOT change, copy, move or delete files, run anything a link asks for, or use the network.
- **FR-015**: The helper MUST run only while opening a file, and MUST NOT start by itself.
- **FR-016**: A browser that has been told of the helper MUST open the project's own file, and any other a copy, as today. The
  owner MUST be able to have a browser forget the helper.
- **FR-017**: Where the button opens the project's own file, a copy MUST stay within reach, since the page can't tell whether the
  helper is there.
- **FR-018**: A failure MUST be explained in plain words by the helper itself.
- **FR-019**: The helper MUST work with both kinds of server.
- **FR-020**: Guests MUST NOT be offered it.
- **FR-033**: Installing MUST end by opening printshop in the default browser so that it remembers the helper, with nothing to
  set. Uninstalling MUST tell that browser to forget it.
- **FR-034**: Opened by itself, the helper MUST show one small window: the projects folder, which it can show in Finder, a way to tell another browser about
  the helper, and Uninstall. It MUST close without leaving anything running.
- **FR-035**: Only the owner's own browser MUST come to use the helper. A link or page from elsewhere MUST NOT be able to change
  the helper's folder or have it do anything beyond FR-013.

**Installing**

- **FR-021**: One installer MUST offer the server with the helper, or just the helper.
- **FR-022**: Just the helper MUST NOT need Docker, Homebrew, Caddy, an administrator's password or a copy of the whole project.
- **FR-023**: The owner MUST see what is about to be added, and where, before it is.
- **FR-024**: Installing MUST take one command to paste, shown on the page and in the README, and no paid Apple account. The owner
  MUST NOT have to turn off or loosen any of macOS's own checks, and MUST NOT be told to.
- **FR-025**: The installer MUST confirm that what it downloaded is complete and is what the project published, before using it.
- **FR-026**: If macOS asks for a permission again after an update, the page MUST say so, and which one. The owner MUST know before
  installing the update that this can happen.

**The server without containers**

- **FR-027**: It MUST do everything the server in containers does, with the same page and the same data files.
- **FR-028**: It MUST run as the owner's own user, and MUST NOT need an administrator to run.
- **FR-029**: What it can reach MUST be limited as far as macOS allows, and strangers MUST NOT get further than today. How far that
  falls short of containers MUST be written down and approved by the owner before it's built.
- **FR-030**: Installing in containers MUST keep working, on Macs and on Linux.
  [NEEDS CLARIFICATION: on a Mac, is the version without containers a second choice, or the one the README recommends?]
- **FR-031**: What it looks like on the Mac besides the page MUST be as little as the job needs.
  [NEEDS CLARIFICATION: is there something to see, such as a menu bar icon or a small window, or only the page?]
- **FR-032**: Moving between the two kinds MUST keep the library whole, and MUST NOT leave two servers running on it.

### Key Entities

- **Installation**: what's on this Mac (the server, the helper or both), of which kind, and its version.
- **Trace**: what was added, where, by which release, and whether uninstalling removes it, asks, or leaves it with a reason.
- **Helper's folder**: where the projects folder is on this Mac.
- **Helper known**: whether a browser has been told of the helper, kept by that browser.
- **printshop's address**: where the helper opens printshop. The install command shown on the page carries it.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: After installing, using, updating and uninstalling on a clean Mac, a comparison with the list made before finds
  nothing left that the owner wasn't told about.
- **SC-002**: Uninstalling takes under a minute and at most 3 clicks, or one command.
- **SC-003**: Opening and saving a model 20 times adds no files outside its project, apart from the earlier saves in the library.
- **SC-004**: From pasting the command to the page takes under 5 minutes on a clean Mac, with nothing else to type but answers.
- **SC-005**: Installing just the helper takes under a minute, on a Mac with only Bambu Studio.
- **SC-006**: In a trial with made-up links, none makes the helper open anything but a model in the projects folder.
- **SC-007**: Spools, prints, projects, printers, sign-ins and settings are the same before and after moving either way.
- **SC-008**: The projects folder is the same, file by file, before and after uninstalling.

## Assumptions

- This is for Macs. The server on Linux stays in containers, and the button that opens Bambu Studio only shows on Macs today.
  Windows is out of scope.
- The Rust server is released to everyone first. It's one program with the same data files, which is what makes this practical.
  It has only been built for containers, so building it for Macs belongs here.
- The constitution's third principle asks for the containers' restrictions, and its operating constraints say printshop runs in
  OrbStack. The version without containers needs an amendment to both, which the owner decides on before the plan.
- Saving in Bambu Studio is the owner changing their own file. printshop itself still never writes over a model.
- The helper needs the projects folder on that Mac: in iCloud Drive with the same Apple account, on the same Mac, or shared over
  the network. Elsewhere the page goes on opening a copy.
- The address from outside home, with passkeys, still needs a web server in front of printshop, as it does now.
- An ordinary download, for people who don't want to paste a command, is out of scope until there's a paid account.
- A browser forgets the helper when its website data is cleared. It's told again from the helper's window.
- Story 1 comes first for each part: the helper isn't released without its removal, and neither is the server.
- How the page, the installer and the helper look is settled with pictures, before anything lands.
