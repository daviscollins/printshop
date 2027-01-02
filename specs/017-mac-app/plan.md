# Implementation Plan: the Helper and its Installer

**Branch**: `017-mac-app` (made on `next` in the dev worktree) | **Date**: 2027-01-01 | **Spec**: [spec.md](./spec.md)

The first round only: stories 1 and 2, and story 3 for just the helper.

## Summary

A small Mac app answers a link of its own and hands the project's `.3mf` file to Bambu Studio. One pasted command installs it
in `~/Applications`, and everything it needs is inside the app. The page learns that it's there from the installer, and then
uses the link in place of the copy. The server doesn't change.

## Technical Context

**Language**: Swift with AppKit for the helper; Bash for the installer; TypeScript and Svelte for the page
**Packages**: none
**Runs on**: macOS 13 or later, Apple's and Intel's processors
**Built**: on GitHub's Macs for each release, and attached to it with the installer
**Storage**: a `config.json` inside the app (projects folder, printshop's address); one choice in the browser
**Testing**: the rules for what may be opened, as Swift checks; `npm test`; an install, use and uninstall check that compares
the Mac before and after

## Constitution Check

| Principle | How this stands |
|---|---|
| I. Nothing lost | Pass. The helper writes no file. printshop already copies each version it sees, so a save over a file keeps the one before |
| II. Read-only | Pass. Nothing new goes to the printer or Bambu |
| III. Closed by default | Pass. Guests aren't offered it; the helper opens only `.3mf` files inside one folder |
| IV. Small, built on the platform | **A departure for the owner**: a second compiled language. Only a Mac app can answer a link and open a file, and Swift is what macOS provides for that. No packages, no service, nothing left running |
| V. Checked before it's done | Opening in Bambu Studio can only be tried on a Mac that has it |
| VI. Calm, aligned, faithful | Pass once pictures of the window and the page are approved |

## How it works

**The command** is shown on the page and in the README, with the address the page is at:

```text
curl -fsSL https://github.com/daviscollins/printshop/releases/latest/download/install-helper.sh | bash -s -- <address>
```

The script says what it will add, asks for the projects folder only if the usual one isn't there, downloads the app and checks
it against the sum written into the script, writes `config.json`, signs the app, moves it into place in one step, and opens
`<address>/#helper=on`. Run again, it offers to update, repair, change the folder or uninstall.

**The link** is `printshop-helper://open?path=<project and file>`. The helper opens it only if the file, with every link in the
file system followed, is a `.3mf` inside the projects folder. A file that's still in iCloud is fetched first, with a small
window that can be canceled. Anything else gets a message in plain words.

**The window**, opening the helper by itself: the projects folder, a button that tells the default browser, and Uninstall.

**Uninstall** lists what goes and what stays, opens `<address>/#helper=off`, clears the app's permissions and registration, and
removes the app. Everything is in the one app, so dragging it to the Trash leaves nothing running.

**The page** reads `#helper=on` or `off` before anything drops it, and keeps it in the browser. With it on, "Open in Bambu
Studio" uses the link, and a copy stays within reach. Settings shows the install command on a Mac.

## Source Code

```text
helper/
├── build.sh
├── Rules.swift           # what may be opened (tested, no windows)
├── App.swift             # the link, the window, uninstall
├── Info.plist
├── install.sh            # the release build writes the download's sum into it
├── check.sh              # builds, runs the checks, and compares before and after
└── checks.swift
.github/workflows/helper.yml
web/src/lib/helper.ts     # what the browser knows, and the link (tested)
web/src/projects/changes.ts
web/src/shell/Settings.svelte
README.md, PRINTSHOP.md
```

**The release build** runs once a release's notes are published, and attaches the app and the installer to it.

## Order of work

1. The rules and their checks.
2. The app, and a try with Bambu Studio on a Mac that has it, from a made-up projects folder.
3. The installer and uninstall, with the before and after comparison.
4. Pictures of the window and the page, then the page.
5. The release build.

## Open, to try first

- **Web apps in the Dock keep their own storage**, so the installer's visit to the default browser probably doesn't reach one.
  If it doesn't, Settings there needs a way to say the helper is installed. That goes a step past "the helper tells it".
- What Safari shows for the link once the helper is gone.
- Which permission macOS asks for when the helper looks into iCloud Drive, and whether an update asks again.
- Bambu Studio's identifier, and what it does with a file when it's already open with unsaved changes.
