# Research: printshop as a Mac App

What was found on 2026-12-30, while drafting the spec, by reading code. Nothing was built or tried.

## 1. Why a helper is needed to open the project's own file

- The page opens `bambustudioopen://` with the address of a copy (`web/src/projects/changes.ts`).
- In Bambu Studio's source, tag `v02.09.02.65` (`GUI_App::MacOpenURL` and `Plater::import_model_id`), that link goes on only if it
  starts with `http://` or `https://`. The file is always saved to the `download_path` in Bambu Studio's settings, with a
  number added if the name is taken.
- For any address but Bambu's own, it first asks whether to open a file that isn't from a trusted site. Opening the file itself
  wouldn't ask.
- Files over 500 MB are refused by that download.
- So the page needs a kind of link of its own, answered by an app on that Mac. The link would carry the project and file name,
  and the helper would add where the projects folder is. The server only knows it as `/prints`.
- Any website can use such a link. That's why the helper has to check what it's asked for (FR-013, FR-014).
- `app/printshop/saves.py` keeps up to 15 saves of each file, for files up to 300 MB, and 2 GB in all.

## 2. What setup leaves on a Mac today

From `setup.sh`, `https.sh`, `bonjour.sh` and `update.sh`.

| What | Where | When |
|---|---|---|
| printshop's folder, with `data`, `.env`, `updates`, `https` | where the owner put it | always |
| Containers `printshop` and `printshop-net`, their network and images | Docker | always |
| Images of the version before, and Docker's build cache | Docker | after an update or a build |
| Up to three blocks | Caddy's `Caddyfile` | one always, one each for `LOCAL_HTTPS` and `PUBLIC_HOST` |
| A backup for each block, `Caddyfile.bak-printshop-…` | beside the `Caddyfile` | whenever a block is added |
| A line for `printshop.local` | `/etc/hosts`, with the Mac password | always |
| `local.printshop-bonjour.plist` | `~/Library/LaunchAgents` | always |
| `local.printshop-update.plist` | `~/Library/LaunchAgents` | with updates from the page |
| Trust in the certificate for `printshop.local` | every device it was installed on | with `LOCAL_HTTPS` |
| Passkeys, and choices kept by the browser | iCloud Keychain, each browser | with `PUBLIC_HOST`; always |
| `project.json` | each project's folder | when something is written about a project |

- The owner installs Docker or OrbStack, Homebrew and Caddy themselves, so they aren't printshop's to remove.
- Early releases used other names for the first LaunchAgent. `setup.sh` already looks for them.
- On Linux there are two systemd units in `~/.config/systemd/user`, and lingering may have been turned on.
- `UPDATES=0 ./setup.sh` already removes one of its own parts, so there's an example to follow.

## 3. What the containers do that would need replacing

| Today | Without containers |
|---|---|
| The firewall in `net/rules.sh`: the internet, and port 8883 at home addresses. Nothing else at home. | To find out: what macOS offers an ordinary app |
| A read-only system without privileges, which sees only its own folders | To find out: App Sandbox, and whether it allows a projects folder in iCloud Drive |
| `tesseract` and `pdftotext`, to read orders | Included in the app, or what macOS has for reading text in pictures and PDFs |
| Caddy, for `printshop.local` without a port number | To find out: whether the app can answer there by itself |
| Images for Linux, built on GitHub | A program for Macs, for Apple's and Intel's processors |
| `update.sh`, built on Git and Docker | Something of its own that keeps the promises of spec 012 |

## 4. To find out before the plan

- Whether section 6 holds on macOS 27.
- Whether things that start by themselves can live inside the app, so that dragging it to the Trash is enough (story 1,
  scenario 4).
- Where the helper keeps the place of the projects folder. FR-010 wants nothing beside the app, but a signed app can't be changed
  after signing.
- Which permissions macOS asks for: the home network, iCloud Drive, starting at login. And whether what's remembered about them can
  be removed too.
- What happens when Bambu Studio is handed a file that's still in iCloud.
- Whether the page can notice that the helper is missing. The spec assumes that it can't, so the helper tells it (decided
  2027-01-01). What Safari and Chrome do with a link that no app answers hasn't been tried.
- Whether opening printshop from the installer reaches the same browser storage as the owner's own tabs, also when printshop
  was added to the Dock.
- Which parts can be tested on a clean Mac without a second computer, such as a virtual one.

## 5. What the Rust server already settles

From [spec 016](https://github.com/daviscollins/printshop/tree/rust/specs/016-rust-server) and its code on the `rust` branch.

- The server is one compiled program. Its packages are compiled in, so there's no Python to include or install.
- Only two outside programs are left: `tesseract` and `pdftotext`, both started from `order_text.rs`. They read files that others
  made, and count on the container to keep them in.
- Measured there: ready 25 ms after starting, and 15 MB of memory after three minutes with two printers. Small enough to always
  run on someone's everyday Mac.
- It uses the data files of the server before it, in place. Moving between containers and none is then moving one folder, not
  converting anything.
- `compare/` gives two servers the same data, printer reports and requests, and lists every difference. It can show that the
  server without containers does the same (FR-027).
- It knows what macOS says about a file that's only in iCloud (`projects.rs`).
- It has only been built for Linux, inside a container. Nothing shows yet that it builds or runs on macOS.

## 6. Installing without a paid Apple account

Read on 2026-12-30, not tried. The sources go up to macOS 26.

- **Decision**: no paid account at first. One command to paste into Terminal, and an app with the free, "ad hoc" signature.
- macOS checks apps that carry the mark a browser puts on downloads. Tools such as `curl` and `tar`
  [don't add or pass on that mark](https://developer.apple.com/forums/thread/706442).
- In a [test on macOS 26.6.1](https://eclecticlight.co/2026/08/11/how-can-you-run-code-that-hasnt-been-notarised/), an app with only
  an ad hoc signature opened without a warning when it had no mark. With the mark it went to the Trash. An app without any
  signature never opens on Apple's processors.
- macOS [can't tell that a new build is the same app](https://developer.apple.com/forums/thread/795739) with an ad hoc signature, so
  permissions given to the server may be asked for again after an update.
- **To find out**: whether a certificate of the project's own, made for free, gives the app a lasting identity.
- **Alternatives considered**: a paid account, for $99 a year. It allows an ordinary download, and lasting permissions. Worth it once
  the server is offered to people who don't use Terminal.

## 7. A throwaway helper, tried on 2027-01-01

On macOS 27.3.1 with only Apple's Command Line Tools (Swift 6.4.4). The app had no window, and was removed afterwards.

- One app for both Apple's and Intel's processors builds with `swiftc` and `lipo`, is 120 KB, and takes an ad hoc signature.
  The Intel half builds with a linker warning about a compatibility library, and hasn't been run.
- From `~/Applications` it got a link of its own kind, with the escaped path intact. From a folder under `/private/tmp` macOS
  found no app for the link.
- A file written into the app before signing is read back, so the helper needs no settings file outside itself.
- No file or folder with its name showed up in `~/Library`, installed or removed. This says nothing about an app with a window,
  or about permissions macOS keeps in its own database.

Not tried: Safari, asking for the projects folder in iCloud Drive, and handing a file to Bambu Studio, which isn't installed on
that Mac.

## 8. The helper with Bambu Studio, tried on 2027-01-01

Bambu Studio 02.09.02.65, identifier `com.bambulab.bambu-studio`.

- The helper's link opened a file from an iCloud Drive projects folder in Bambu Studio, with no permission question.
- A project saved by Bambu Studio: Save wrote the same file, and printshop kept a copy of the new version.
- A `.3mf` from other software: only its shapes are loaded, and Save asks where to put it. It doesn't write over the file.
- Once, right after Bambu Studio had been ended, the link didn't leave it running. The next try did. Not explained.
