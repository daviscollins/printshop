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

**Changed 2027-01-01**: the app comes as a disk image, still with no paid account, and the owner allows it with
[Open Anyway](https://support.apple.com/guide/mac-help/mh40616/mac). To settle in the plan:

- Try it: a downloaded app with only an ad hoc signature, allowed that way on a current macOS.
- A disk image can't write settings into the app and sign it again, as the helper's script does. They have to be kept
  somewhere else, within FR-009 and FR-010.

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

## 9. The menu bar, found with the helper on 2027-01-01

The helper showed a window but left Finder's menu bar up, because it set no menus of its own. Fixed in `helper/App.swift`,
and seen working by the owner: the menus are set before the app becomes a regular one, only when there's a window. The Mac
app does the same, from the same code where it can.

## 10. Fencing and order reading, tried on 2027-01-01

macOS 27.3.1, with small made-up programs, not the server.

- Under a `sandbox-exec` profile, a program read its allowed folder and not another, connected out on port 443 and not 80,
  couldn't start another program, and could still listen on port 99 for the network, without a password.
- A profile can name only `*` or `localhost` as a host, so it can't separate home addresses from the internet.
- **Decision**: a profile of the app's own. **Alternative**: Apple's App Sandbox, which leaves a container folder in
  `~/Library` and limits ports no further.
- Vision read a drawn order, and PDFKit a PDF of it, line for line, also under a profile with no network. Clean, made-up
  input: real screenshots and PDFs with columns still have to be compared.
- **Decision**: a small reader inside the app, started as the two programs are today.

## 11. The server built on a Mac, tried on 2027-01-01

macOS 27.3.1 on Apple's processor, Rust 1.101.0, the code unchanged.

- It builds, in under a minute, and `clippy` has nothing to say.
- All tests pass but one, `many_small_files_dont_add_up`, which reads how much memory it used from `/proc`, as only Linux has.
- Under a fence like the plan's, with empty data, it started, served the page and its data, and used 14 MB.
- It couldn't check for updates (`UnknownIssuer`): `client.rs` reads `/etc/ssl/certs/ca-certificates.crt`, which a Mac
  doesn't have.
- Not tried: a printer, Bambu's sign-in, an iCloud projects folder, other devices, Intel.
- **Fixed the same day**: with both changes all 296 tests pass on the Mac, and the fenced server's update check reaches GitHub.
  The containers' checks and `compare/visitors.py` pass too.

## 12. The fenced server on a real iCloud projects folder, tried on 2027-01-01

The server from section 11, allowed to read the folder and not to write to it, with its data in a temporary folder.

- It listed the projects and copied versions into its data, with no error. Every file in the folder was the same afterwards.
- All the files were on the disk, so a file that's only in iCloud wasn't tried. Nor was writing notes into the folder.
- It ran from a terminal's permissions, so this says nothing about what macOS will ask of the app.
- Its message for a refused folder names OrbStack, which needs Mac wording.

## 13. Writing to iCloud Drive, and a file that's only there, tried on 2027-01-01

The same fenced server, allowed to write in one made-up folder in iCloud Drive, removed afterwards.

- Creating a project, adding a model and renaming the project all worked, with `project.json` written.
- With the model evicted from the disk (`brctl evict`), listing it with fresh data showed it as only in iCloud and didn't
  download it. Asking for the file downloaded it, and its bytes were right.
- A list made from data already saved still called an evicted file local (`"cloud": false`). Not looked into, and not compared
  with containers.
- Still to try: a large file, no internet, and the app's own macOS permission.

## 14. A login item with an ad hoc signature, tried on 2027-01-01

macOS 27.3.1. A throwaway app in `/Applications` with a background item inside it (`SMAppService.agent`), removed afterwards.

- Turning it on worked with no approval to give, and it ran at once. Ended by hand, it was started again.
- **After the app was replaced by another build, it no longer started** (`EX_CONFIG`, 78). Turning it on again wasn't enough;
  off and then on was.
- Moved to the Trash, it went on running. In an earlier try it wasn't started again once ended there.
- Turning it off stopped it, and launchd knew nothing of it afterwards.
- **Decision**: it stays the design. The app turns it off before an update and on after, and does both when it opens and finds
  the server not running.
- Not tried: a restart or logging in again, what's left in System Settings after the Trash, and a downloaded copy.

## 15. A test copy of the app, tried on 2027-01-01

macOS 27.3.1, Apple's processor, as `printshop test.app` with a made-up projects folder.

- Setting up, serving, the announced name, reading a made-up order as a picture and as a PDF, and uninstalling both kinds
  worked. After uninstalling, nothing with its name was left in `~/Library` or running.
- **Vision fails in the fence** unless it can write the app's own cache folder.
- A replaced app's server stayed down (`EX_CONFIG`) until the app was opened, which brought it back. The same happened
  setting up a build that wasn't the one set up before.
- The owner was asked once to allow the local network. Which program asked isn't known.
- Not tried: a printer, Bambu, an iCloud folder from the app, opening a file from its link, another device, a restart, Intel,
  and a downloaded copy.

**Local Network after uninstalling**, seen on 2027-01-01: the owner's list in System Settings had no printshop row. macOS's
own record (`/Library/Preferences/com.apple.networkextension.plist`) still names `local.printshop-test` and
`printshop-server`, and Apple's engineers say there's no supported way to clear such records
([forum thread](https://developer.apple.com/forums/thread/766270)). **Decision**: uninstalling says nothing about it, since
there's nothing to see. Check again once the app has talked to a real printer, which is what needs this permission.

## 16. The disk image, tried on 2027-01-01

A test image made by `mac/dmg.sh` (8 MB), marked by hand as a browser marks a download, then mounted and copied.

- The copied app and the programs inside it carry the mark, the signature is intact, and `spctl` rejects it, as expected.
- The owner then allowed it with **Open Anyway**. Set up afterwards, the server inside started and answers, with no
  second prompt from Gatekeeper, and the app reached Running.

## 17. Updating the app, tried on 2027-01-02

A test copy on macOS 27.3.1, updated through the page's own requests, from made-up releases on the same Mac.

| Release | What happened |
|---|---|
| A good one | installed in 17 seconds, and the window opened again |
| One whose sum doesn't fit | `failed`, nothing changed |
| One whose server doesn't start | put back by itself. It took 2.5 minutes, and a shorter wait since then should make that about 1 |
| One cut off after the apps changed places | put back when the app was opened |

- **macOS remembers the exact program a login item was turned on with** (a launch constraint on its `cdhash`, as there's no
  team), and refuses the one in a replaced app. It makes a new note only after a second refused start, which it puts off for
  10 seconds, and then once the item has been off and on. `Login.restart` does just that, in about 12 seconds.
- **Intel**: under Rosetta all the server's tests pass. The accurate text reader of Vision fails there and the fast one works,
  so `printshop-read` falls back to it. A real Intel Mac hasn't been tried.
- An app may replace itself in `/Applications` without a question, when it wasn't a download. One that was, and was allowed
  with Open Anyway, hasn't been tried.
- **The fence was too wide**: the server could write its own settings, and so choose another projects folder, and the app. Now it
  writes only the library, the projects, its requests and the reader's cache, and can't have macOS open anything either. Tried
  from inside with a small program. Foundation leaves "/private" out of real paths, which the fence needs; `realpath` doesn't.
- After a power cut in the seconds between the apps changing places and the restart, nothing runs until the app is opened.

## 18. After a review, on 2027-01-02

Somebody who knew nothing of the work went through the release. What was found and changed:

- **Uninstall could delete a library that was kept**, when the Mac was set up again for only opening files. Now the library goes
  only with its box ticked, and the box is there whenever there's a library. Clicked through on a test copy.
- **Two servers on one library** were possible after the agent was killed. The server takes a lock and ends with its agent.
- The fence let the server use the shared temporary folders and read `/opt`. It has a folder of its own now.
- An app that announces a name itself needs the Local Network permission, and waits for it silently. Apple's `dns-sd` doesn't, so
  the agent uses that, with a shell around it that ends it when the agent is gone.
- A release is drafted with its disk image before it's published, so there's never one without a download.
- Going back after a version that doesn't start takes 81 seconds.
- **Left as it is, for the owner**: on any network, everyone counts as the owner, as in containers. The README warns about laptops.
