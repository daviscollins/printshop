# Implementation Plan: the Mac App

**Branch**: `017-mac-app` | **Date**: 2027-01-01 | **Spec**: [spec.md](./spec.md)

The second round: story 4, the server parts of stories 1 and 3, and the disk image. [plan.md](./plan.md) is the first round,
the helper. Moving out of containers (story 5) is later.

## Summary

One app, `printshop.app`, on a disk image. It grows out of the helper: the same window, menu bar and file opening, plus the
Rust server inside, started at login and fenced in by a macOS sandbox profile. On its first launch it asks whether to run
printshop here or only to open files.

## Technical Context

**Language**: Swift and SwiftUI for the app; the server stays Rust
**Packages**: none new. Vision and PDFKit, part of macOS, replace Tesseract and pdftotext
**Runs on**: macOS 13 or later, Apple's and Intel's processors
**Built**: on GitHub's Macs for each release, as a disk image with its sum
**Storage**: `~/Library/Application Support/printshop`, with the same data files as in containers
**Testing**: the server's own checks on a Mac, made-up orders through both kinds of reader, `compare/` between the two kinds,
and an install, use and uninstall comparison

## Constitution Check (2.2.0)

| Principle | How this stands |
|---|---|
| I. Nothing lost | Pass. Same server, same files. An update copies the data first and goes back if it fails |
| II. Read-only | Pass. Nothing new goes to the printer or Bambu |
| III. Closed by default | Pass only once the gaps below are approved, and the server itself refuses addresses from outside home |
| IV. Small, built on the platform | A second compiled language, as in the first round. No new packages or services |
| V. Checked before it's done | Intel, and a clean Mac, can't be tried on this one alone |
| VI. Calm, aligned, faithful | Pictures of the windows are approved before they're built into a release |

## What's in the app

| Part | Does |
|---|---|
| The app | First launch, the window, the menu bar, opening files, updating, uninstalling. Announces `printshop.local` |
| A login item inside the app | Starts the server under the sandbox profile and restarts it if it stops |
| `printshop` | The server, told where things are by `APP_DIR`, `DATA_DIR`, `PRINTS_DIR`, `UPDATES_DIR` and `PORT` |
| `printshop-read` | Reads one picture or PDF from its input and writes the text, as the two programs did |
| The page | As built for a release |

## The windows

In the helper's style, 380 points wide, with the buttons in cards one width. Pictures approved by the owner on 2027-01-01.

1. **First launch**: "What is this Mac for?" Run printshop here, or only open files.
2. **Before setting up**: the projects folder, that it starts when you log in, and where the library is kept.
3. **After**: Running, the address, the projects folder, another Mac ("How?"), Open in Browser, Uninstall.
4. **Uninstall**: project files stay, and a box to also delete the library. On a Mac that only opens files, there's no box
   and no word of the library.

**The disk image's window**, approved on 2027-01-02: the sign-in screen's mat and lamp, the app and Applications on pale
labels, and a strand of the icon's filament, looped once, as the arrow between them (`mac/disk/background.svg`).

## Changes to the server

Few, and containers behave as before.

1. `order_text.rs` starts `printshop-read` on a Mac.
2. Without Caddy in front, it refuses callers whose address isn't a home one or this Mac. Today Caddy does that, and everyone
   at home counts as the owner.
3. Messages that say to run `setup.sh` or mention containers get Mac wording.
4. Done: it trusts certificates from `/etc/ssl/cert.pem` on a Mac. It looked only where Linux keeps them.

## The fence, and where it's weaker than containers (FR-029)

The profile allows the server to read and write its own folder and the projects folder, and nothing else under `/Users` or
`/Volumes`; to start only `printshop-read`; to answer callers; and to connect out only on ports 443 and 8883, and to look names
up.

| Containers today | The Mac app |
|---|---|
| At home, reaches only the printer's port | macOS can't tell home from the internet: it could reach **any home device on port 443 or 8883**, such as a router's settings page |
| Sees only its own folders | Your other files are closed to it; macOS's own folders and installed apps stay readable |
| A separate, read-only system | Runs as your own user on your own macOS |
| A firewall that's a long-standing part of Linux | The profile uses `sandbox-exec`, which works on macOS 27 but which Apple marks as old and could remove |

These only matter if someone has already taken over the server. **Approved by the owner on 2027-01-01.**

## Keeping the spec's promises

- **Two places (FR-009)**: the app and the folder above. An app only dragged to the Trash keeps its server running until it
  restarts the Mac; Uninstall stops it at once.
- **Port**: 80, which needs no password when listening for the whole network. If something else has it, another is used and the
  window shows the address. This Mac opens `http://localhost`, so `/etc/hosts` isn't touched.
- **Updates (spec 012)**: the page asks as it does now, through the same two files; the app answers them. It downloads the new
  app itself, checks its sum, copies the data, turns the login item off, swaps, turns it on, and goes back if the server
  doesn't answer.
- **A copy dragged over the old one**: the server won't start until the app is opened, which turns the login item off and on.
  The README says to open it after replacing it.
- **Helper only (FR-010)**: a disk image can't be told the folder as the script is. The app keeps it in its macOS
  preferences, one file, removed by Uninstall but left by dragging to the Trash. **A departure for the owner.**
- **Address on a second Mac**: the app looks for `printshop.local`, and asks only if that doesn't answer.

## Source Code

```text
helper/ → mac/            # the app, grown from the helper
server/printshop/src/     # the three changes above
.github/workflows/mac.yml # builds the disk image; replaces helper.yml
```

## Built on 2027-01-01

Orders of work 1 to 4 are done for Apple's processors, and `mac/dmg.sh` makes the disk image. Open Anyway was tried by the
owner and works. Updates work on a test copy ([section 17](./research.md)).
On 2027-01-02 the helper was folded into the app: `helper/`, its installer and its workflow are gone, as they were never in
a release. The app is built for both kinds of Mac, `mac.yml` attaches it to releases, Settings offers it, and `uninstall.sh`
is there for containers (FR-008). Still to try, all needing the owner or a release: a real printer, Bambu, opening a file
from the page with the app, other devices at home, a restart, a downloaded copy replacing itself, a real Intel Mac, and
`mac.yml`, which hasn't run on GitHub.

- **A third place (FR-009)**: macOS's text reading keeps a cache in `~/Library/Caches/<identifier>`, which the fence
  allows and Uninstall removes. **For the owner to know.**
- Projects folder and address of a files-only Mac are in its preferences; Uninstall removes them after the app has quit.
- After uninstalling with the library kept, a message says where it is.

## Order of work

1. Done: it builds on a Mac, and its tests pass ([research.md](./research.md), section 11).
2. The fence around the real server. Reading and writing in iCloud Drive work, with files that are only there
   ([research.md](./research.md), sections 12 and 13); a printer is still to try.
3. `printshop-read`, compared with the containers on made-up orders, columns included.
4. The app: login item, first launch, window, uninstall. Pictures first.
5. The disk image, then Open Anyway, permissions and uninstall on a clean Mac.
6. Updates.

## Open, to try first

- Whether it builds for Intel Macs.
- The login item works with an ad hoc signature ([research.md](./research.md), section 14). Still to try: a restart, and
  whether an app that was downloaded may replace itself to update ([section 17](./research.md): one that wasn't may).
- What macOS asks about the home network, the firewall and iCloud Drive, and whether it asks again after an update.
- Whether this Mac finds `printshop.local` announced by itself.
