# printshop

Filament library for a Bambu Lab P2S, X2D, H3C, P3C, P1S, A1 or A1 mini with an AMS. Which one an installation has is picked in setup (`model` in `data/printer.json`), and it can have several. Open http://printshop.local, or the web address in `PUBLIC_HOST` with a passkey (then printshop.local redirects there). On the Mac it runs on, http://localhost:8098 works without signing in, which is the way in if the domain or passkey ever fails.

Details of one particular installation (its address, DNS, neighbors) belong in `PRINTSHOP.local.md` and `.env`, which git ignores. **If `PRINTSHOP.local.md` exists, read it too.** Never put them in this file.

## What printshop is for
A filament and project desk for Bambu Lab owners. When weighing a feature or a design, keep it:
- **Fun.** The desk and its quirks are part of the point.
- **Easy to use.** Simple to set up and to understand, without a second server to run.
- **Safe.** It only reads from the printer and Bambu, never overwrites project files, and stays behind its sign-in and firewall.
- **Modern.** It looks and feels current, using what today's browsers can do.

## Working on a print project with the owner (read this first)
Projects live in iCloud Drive > `3D Prints` (`~/Library/Mobile Documents/com~apple~CloudDocs/3D Prints`), one folder each, which may be sorted into folders of folders. printshop shows that folder.
1. **Put files you make straight into the project's folder there.** Don't leave them for the owner to download and move. Start a new folder for a new project.
2. **Never save over or delete a file. Every change is a new file**, named `<piece>_<what changed>.3mf`, e.g. `toothpaste_roller_P2S_flat_side.3mf`. A project is made of pieces, and a piece can have several files.
3. **Record it** in `project.json` in the project's own folder, never in one inside it or around it, since a folder with that file is a project by itself (create it if missing, keep what's there): `"files": {"<file name>": {"by": "Claude", "note": "<what changed and why>", "part": "<piece>"}}`. **Always write `part` when the file belongs to a piece that's already there**, with the piece's name as printshop shows it, and write it for the piece's other files too if they don't have it: names alone only group files when they plainly match. Leave it out for a new piece. Other file fields: `result` (good, ok, failed), `current` (true marks it as the one to print in its piece; that's the owner's to say, so leave it alone unless they ask). Top level: `status` (idea, active, done, paused) `notes` and `link` (where the model came from). Read the notes first; they hold decisions like "don't change the click mechanism".
4. Set files up for the installation's printer (`model` in `data/printer.json`, P2S if missing; ask which one if `more` has others), the nozzle that's on it and its AMS. Pick filament from `data/library.json`.
5. A 3MF only gets a picture in printshop if it has `Metadata/plate_1.png`, so include one.
6. Files that show 0 disk blocks are only in iCloud. A container or the device shell can't read them ("Resource deadlock avoided"); staging one downloads it.
7. What came out of the printer is in `data/prints.json`.

## Layout of ~/printshop
- `compose.yaml`: OrbStack project `printshop`, two containers: `printshop` and `printshop-net`, which holds its network and firewall. Port 127.0.0.1:8098.
- `net/rules.sh`: the firewall. printshop can answer visitors, reach the internet (Bambu's cloud) and reach port 8883 at home (the printer). The rest of the Mac, other containers and the home network are blocked, so a break-in stays inside. If the rules can't be set, printshop doesn't start. Anything new it should talk to at home needs a line there.
- `server/`: the server, in Rust. `rules/` is everything printshop decides, and can't reach files, the network or the clock; `printshop/` is the program around it. `PACKAGES.md` says what each package is for, and every new one needs a reason there. In `server/rules/src/`:
  - `shop.rs` is everything that's shared, and the only place where it changes: each `Event` lists all that follows from it. `view/` is what the page is sent, and `view/guest.rs` what a guest gets of it.
  - `printers.rs` has the list of printers, `setup.rs` adds and changes them, and `models.rs` holds what differs between printer models (`web/src/lib/models.ts` has what only the page shows).
  - `spools.rs` keeps the spools and `parts.rs` the accessories, with `parts/in_use.rs` for which printer uses one. `spools/sync.rs` matches spools with what the printer (`printer/report.rs`) and the Bambu account (`spools/cloud.rs`) report. `care.rs` has the upkeep and `ideas.rs` the MakerWorld ideas.
  - `orders.rs` reads Bambu orders as text, with `orders/email.rs`, `orders/lines.rs` (filament) and `orders/accessories.rs` (everything else). It matches the 5-digit color code to `sku` in the catalog.
  - `projects.rs` is what's known of the 3D Prints folder, with `projects/names.rs` (sorting files into pieces). `prints.rs` is the log of prints, and `usage.rs` what they used.
  - `catalog.json`: Bambu's official filament colors, from Bambu Studio's source. The demo has a copy.
- In `server/printshop/src/`:
  - `routes.rs` is the list of everything it answers and who may ask, the same as `specs/016-rust-server/contracts/http-routes.md`, which a test compares. `access.rs` decides who somebody is, and `sign_in.rs` has the passkeys and guest links. `web.rs` is the web server.
  - `shared.rs` has the one lock, and `files.rs` reads and saves the data files.
  - `follow.rs` keeps the connection to each printer, over `connection.rs` and `mqtt.rs`. `bambu.rs` reads the cloud, and `updates.rs` looks for releases.
  - `folder.rs`, `projects.rs`, `saves.rs`, `pictures.rs` and `threemf.rs` are the 3D Prints folder. Never deletes or overwrites there. `order_text.rs` gets the text out of screenshots (tesseract) and PDFs.
- `app/static/`: the sign-in page and the icons. `passkey.sh` makes a one-time link to add a passkey; `passkey.sh reset` removes all.
- `web/`: the page, in Svelte 5 and TypeScript. `npm run build` there writes `app/dist/`, which the server serves; git ignores it on `dev`, and only releases on `main` contain it. In `web/src/`:
  - `App.svelte` puts the page together and `store.svelte.ts` holds what the server sent; `types.ts` describes it.
  - One folder for each part of the page: `desk/` (lamp, mat, tools, cats), `printer/` (the panel on the desk), `filament/`, `equipment/`, `projects/`, `orders/` (importing), `setup/` (the setup wizard), `guests/`, `shell/` (header, tabs, footer, folding phones).
  - `viewer/` is the 3D view and `lib/` is what they all share. `styles/` loads in the order `index.css` lists.
- `data/saves/`: a copy of every save of every model file (15 per file, 2 GB in all), listed in `data/saves.json`. Only copies that are taken off that list are ever deleted.
- `data/*.unreadable-*.json`: a data file that couldn't be read (`files.rs`). It's set aside and a new one started, so put right what's wrong in it and rename it back while printshop is stopped. `library.json` is the exception: printshop won't start with a damaged one.
- `server/Dockerfile`: compiles the server, and adds the two tools that read screenshots and PDFs. `MALLOC_ARENA_MAX` in it keeps memory down when many connect at once.
- **Prebuilt images.** Each release tag makes `.github/workflows/images.yml` publish both images, for Intel and ARM, each built on a machine of its kind, to `ghcr.io/daviscollins/printshop` and `printshop-net`. `compose.yaml` lists them as `cache_from`, so `docker compose build` downloads what matches and builds what doesn't. Compiling needs 2 GB of free memory: a recent Mac takes about a minute, a small computer much longer. The local names stay `printshop:local` and `printshop-net:local`, which `update.sh` relies on. All base images are pinned by digest: move them on before a release (`docker buildx imagetools inspect debian:trixie-slim`, the same for `rust:<version>-slim-trixie` and `alpine:3`).
- `data/library.json`: every spool. **Read this first when planning a print.** Daily copies in `data/backups/` (30 kept).
- `data/printer.json`, `data/bambu.json`, `data/auth.json`: printer access code, Bambu login token, sign-ins. Secrets: don't open, print or copy them.
- `bonjour.sh` + LaunchAgent `local.printshop-bonjour`: announces printshop.local to the network.
- Caddy: `http://printshop.local` and `PUBLIC_HOST` blocks in `/opt/homebrew/etc/Caddyfile`, added by `setup.sh`. The first allows private IPs only.
- `LOCAL_HTTPS=1` in `.env`: https://printshop.local, for the 3D view without a public address. Off when empty, and when `PUBLIC_HOST` is set. `https.sh` makes a certificate authority limited to printshop.local and the site's certificate, in `https/` (secret, and not visible to the container). `bonjour.sh` runs it once a day, and it renews the certificate when 60 days are left. Each device trusts the authority once, at http://printshop.local/https. If `https/ca.key` is lost, they all have to do it again. Turning it off leaves its block in the Caddyfile.
- `DEMO_URL` in `.env`: a demo to link to under the sign-in button. Off when empty. `setup.sh` keeps it.

## Setting up the printer

A wizard on the page (`web/src/setup/`) picks the model, connects it and optionally signs in to Bambu. It's offered while no model is picked, and again from Settings, "Connections", where printers are also added, renamed and deleted. The install scripts ask nothing about either.

`data/printer.json` holds `model` and, once connected, `ip`, `serial`, `code` and `pin`. A model can be saved without a connection. The wizard tries a connection before saving it, only on a private address, and never sends the code back; an empty code keeps the saved one for the same printer. The model is told from the start of the serial number, so nothing extra is sent to the printer. At start, an installation from before there were models gets `model` P2S (`migrate` in `printers.rs`). While no model is picked, nothing of any model's is shown: no upkeep, starter kit or hardware list. New prints in `data/prints.json` record their `model`.

**Several printers.** Everything about the first is where it was when there could be only one, so an older printshop still reads it, and what isn't marked with a printer is the first's (`PrinterId::first`). In `printer.json` the others are under `more`, each with an `id` and the same fields. In `library.json` an accessory's `in_use` is `{printer: how many}` (left out when it's one on the first), a slot of another printer is `<id>/0-1`, and `connected` and `tools_seen` are under `by_printer`; `care.json` has `printers`, and a print its `printer`. Spools, projects, the history and the Bambu account are shared. Each printer has a follower with its own connection (`follow.rs`), so one that's off or being changed doesn't disturb the rest. A request that's about a printer names it, and with several one that doesn't is refused, never guessed (`which`). A print counts toward the hours of the printer that made it (`maker`), told by serial number in the account's history. None of it has been tried with two real ones: see `specs/009-multiple-printers/`.

**Deleting a printer** forgets its address, code and certificate, and ends a print it was on as `unknown`. Its accessories stay, in use nowhere, with `was_with`; its upkeep, prints and slots stay under its id; and `removed` in `printer.json` remembers its id, name, model and serial number. Added again it gets all of that back. As the wizard asks for the model first, a new printer is taken to be the last deleted one of its model until its serial number says otherwise (`right_one`).

**A desk for each.** The server sends every printer, and `sitAt` in `lib/desks.ts` puts one printer's things where the page reads "the printer", so the desk and the Equipment tab can't differ. The tray above the desk switches, and each device remembers its last desk (`deskAt`). With one printer there's no tray. The mat stays as tall as the tallest printer needs (`desk/steady.svelte.ts`). The page is designed for up to 5; the wizard says so before adding more. What an accessory fits is worked out in `equipment/fits.ts`, unless the owner said (`for_models`); one that fits none of the printers is on every board, labeled.

Upkeep belongs to one printer: each model's jobs are in `models/jobs.rs`, where a job may name the AMS units it's for (`ams`; the desiccant job is left out with only an AMS lite) or something the printer may lack (`needs`). A job comes round by `days`, `prints`, `hours` of printing or the axes' table, and at once on one of the printer's warnings in its `codes`; one with only `codes` has no date until then. On a change of model `care.json` puts `done` and `since` aside under `shelved` and brings back the new one's (`model` says whose they are; missing means P2S). Another model's prints don't count toward its hours.

On a change of model the other printer's entry on the Equipment tab is kept, no longer in use (`was_on`), and the new one's is used again or added (`swap_printer`); AMS units the new printer can't take go to storage and come back with it, and the others stay. Its plate and hotend come off the same way, and the new model's go back on, or its stock ones are added. The wizard asks which AMS there is (`pick_ams`), offering the ones the model takes (`ams` in `models.rs` and `models.ts`; only an A1 takes an AMS lite). The mini shares the A1's hotends (`hotends`), so one stays on between them, the X2D shares the P2S's, and the mini's plates are 180 mm: a plate records `bed` when it isn't 256, and one of the wrong size is never on. A name is matched to a model whole (`printer_model`, `printerNamed`), so "A1" isn't found in "A1 mini". Hotends carry `fits`, so P2S and P1S ones are never counted together; without it they're P2S. An imported order line listed only for other printers says so, naming the chosen one.

**Racks of tools.** The H3C and P3C change tools. `tools` in `models.rs` and `models.ts` is how many positions the rack has, and `own_ams` (`ownAms`) the AMS that is part of the printer, so setup doesn't ask for one and it's never an accessory (`is_built_in` in `models.rs`). It's told by the type in its `info`, never by its unit number, and its slots have their own bits in `tray_exist_bits`. A slot is marked as printing only when `tray_now` and the extruder's `snow` agree and no tool change is under way (`feeding_a_tool`): either alone credits the wrong spool. Its air is read by zone (`zones`, slots 6 and 8 of an AMS 3H apart from the rest), and a zone is drying only if its `info` says so. The desk draws it in two rows that zigzag like the real ones, even slots at the back (`rowsOf` in `bays.ts`). The tools themselves are read in `tools.rs` and sent as `tools`, one for each position. A tool is known by its `addr_id`, and its `id` only says where it is: below 16 on the head, from 16 up in the rack. Reports may hold just the tools that changed, so they're merged. The nozzle's temperature is the mounted tool's own, because the report's `nozzle_temper` can be a parked one's, and during a tool change there is none. Filament that reaches a tool without the AMS (`vir_slot`) shows on the tool and never counts off a spool. Tools have serial numbers (`sn`), which are never sent to the page. On the desk it wraps to two rows when its bays get narrow (`bays.ts`), and a tube from the upper row comes out beside it. None of it has been tried on a real one: see `specs/008-h3c-p3c-support/`.

**Tools as accessories.** Each tool in a rack is an item of its own (kind `tool`, `parts/tools.rs`), with its `position`, size, material, notes and `hours`. When the printer reports a tool, it's matched by serial number, then by position, then to a spare, and otherwise added. Only a position that changed since the last report (`tools_seen` in `library.json`) is touched, so what was done by hand stays, and nothing is concluded while it prints or changes tools. A tool fits only the printer it was sold for, and any mix of sizes can be on. A loose tool the printer never gave a serial number loses its hours (`forget_hours`), since nothing tells it from the others. Hotends for these printers are spares, never on. A `sn` is in `library.json` but never in what's sent to the page (`view/state.rs`). Putting one of these printers in use sends the external AMS units to storage, and the ones it reports are taken out again (`swap_units`).

**Upkeep of a rack.** Bambu gives hours only for the air filter; the axes, screws and belts come due when the printer warns (`codes`), and the other intervals are printshop's own. Jobs for the AMS's dryer are left out of a P3C's list until it has reported one, which `care.json` remembers. "Lubricant grease" and "Grease for Toolhead" are different and never stand in for each other.

**Saved as another model.** A printer connected before printshop knew its model was saved as a P2S. When its serial number says otherwise (`found` in `printers.rs`, sent to the owner only), the page says so with one button. Nothing switches by itself. Switching keeps the connection, and the prints logged under the old model become the new one's (`change_model` in `prints.rs`), unless the account's history has a real printer of the old model.

**Two nozzles.** A model with two names them in `nozzles`, by the id the printer reports them under: on an X2D, 1 is main and 0 auxiliary (the reverse of an H2D, from Bambu Studio's `N6.json`). Their size, material and temperature come from the report's `device.nozzle` and `device.extruder` only, since the single readings it also sends match neither reliably. An AMS says which nozzle it feeds in bits 8-11 of its `info`; `0xE` with a Filament Track Switch (bit 29 of `aux`) means both. Two hotends of one size can be on (`fit_hotends`): a third takes off the one put on longest ago (`on_at`), and another size takes the others off, since Bambu's X2D FAQ says mixed sizes aren't supported yet. Allow them when its firmware does. None of it has been tried on a real X2D: see `specs/004-x2d-support/research.md`.

The P2S, X2D, H3C, P3C, P1S, A1 and A1 mini are offered (`models.rs` and `models.ts`), and an A1 or mini takes an AMS lite or, through Bambu's hub, the other units. Only a P2S with an AMS 2 Pro has been tried for real: every other printer and AMS is beta until someone has used it. Setup tags those "Beta" (`beta` and `isBetaAms` in `models.ts`) and says no more; the README asks owners to try them and report. Take the tag off when one has been tried. The P1S's upkeep jobs follow Bambu's P1 series maintenance page; its help for finding the connection details comes from third-party guides, What's in each box is in `models.rs`; a P1S's accessory box isn't itemized by Bambu, so only its unclogging pin is listed.

## The Mac app
`mac/` is `printshop.app` (`specs/017-mac-app/`): it runs the server on a Mac without containers, or only opens project files for a printshop that runs elsewhere. Not tried with a real printer yet, so the README calls it beta.

- **The window**: `App.swift` and `Views.swift`. First launch asks what the Mac is for. What was chosen for a server is in `settings.plist`; a Mac that only opens files has it in its preferences.
- **The server**: `Agent.swift` is the login item. It starts the server under a `sandbox-exec` profile, the fence, with `HOME_ONLY=1`, as no Caddy in front keeps strangers out, and announces `printshop.local`. The server takes a lock on the library (`.lock`) and ends when its agent does, so there are never two. The fence lets it write only the library, the projects, its update requests, a temporary folder of its own and the cache that macOS's text reading needs. `Read.swift` is `printshop-read`, which reads orders with Vision and PDFKit in place of Tesseract and pdftotext.
- **Where things are**: `~/Library/Application Support/printshop`, with the library in `data`, what the server says in `printshop.log`, and a cache in `~/Library/Caches/local.printshop`. Uninstall, in the window, removes all but the library. That goes only if its box is ticked, and the box is there whenever there's a library, whatever the Mac is used for now.
- **Opening files**: a `printshop-helper://open?path=` link (the helper was this app's first form, and the code still calls it that). `OpenRules.swift` is all it may open: a `.3mf` inside the projects folder, with every link in the file system followed. A browser learns of the app from `#helper=on` in the address (`prefs.helper`), and the file buttons then use the link, with a copy beside it.
- **Updating**: `Update.swift` is `update.sh` for the app: the same request, steps and reasons (`specs/012-in-app-updates/contracts/helper.md`). It runs as `printshop-app --update`, by itself. macOS refuses a login item's program after the app was replaced; `Login.restart` has the one order that gets past that.
- **Building**: `mac/build.sh <folder>` for both kinds of Mac (Rust with both Mac targets, Xcode 26 or later, the built page in `PAGE`), `mac/dmg.sh <folder>` for the disk image. Its window is `mac/disk/background.svg` with the layout Finder saved in `printshop.DS_Store`; Finder draws names in black, so each has a pale label in the picture. After moving anything there, run it with `LAYOUT=1`.
- **Trying it**: `TEST=1` builds `printshop test.app`, with a name, port (8791), folder, made-up projects (`PROJECTS`) and made-up releases of its own. Never try the real one on a Mac where printshop is in use: both would announce `printshop.local`. `mac/check.sh` tries the rules and the build.

## Spool fields in library.json
`line` is the material as Bambu names it (PETG Basic), `left`/`total`/`tare` are grams (`tare` is the empty spool),
`state` is ordered (on the way), sealed, open or finished, `place` is where it's kept, `dried`/`opened`/`weighed` are dates.
`finished` is the date it was finished, and `empty` the date it was seen to run out, until the owner says what became of it.
`rfid`, `cloud_id`, `bambu`, `seen`, `mount` and `gone` are sync bookkeeping; leave them alone. `slots` holds hand-picked
spools for AMS slots without a Bambu tag, as `<ams>-<slot>` counted from 0.

`refill` is true for filament bought without a spool of its own, as an order says or as set on its card or in Add spool. It
shows only while the spool is sealed or on the way and in no slot (`isRefill` in `filament/spools.ts`): the shelf says
"Sealed • Refill", and searching "refill" finds it. Opening a spool keeps the mark, so setting it back to Sealed makes it a
refill again; only choosing On a spool on its card takes it off, which also opens a sealed one. Bambu's library reporting a
sealed refill as in a printer opens it.

## Where numbers come from
- Printer over the LAN (MQTT 8883): read-only, the only message sent is a status request. Works with LAN Only off on a P2S; an A1 is told to try with it off and turn it on only if it can't connect, as no A1 has been tried.
- A P1S, A1 or A1 mini only reports what changed after its first status, so a tray's `id` and `state` alone leave a loaded slot as it is, and the slot bits say when one empties. It's asked for a full status at most once in 5 minutes, and what's known is kept over a short reconnect. It has no chamber reading. The limit, the readings and which models report like this are in `models.rs`. Made-up reports are all this has been tried with: there's no P1S.
- Bambu's Filament Manager (unofficial cloud API), every 15 minutes: read-only. Changes made here never go to Bambu.
- A spool weighed by hand keeps that weight; later usage is subtracted from it. The printer's estimate going up by 10 g or less is ignored.
- **A roll with a tag never gains filament.** Turning a printer off and on can bring back an estimate from days ago, so when the estimate goes up by more than 10 g, the spool keeps its weight and later usage is subtracted from it (`doubt_reading` in `spools/sync.rs`). When the estimate drops back to about what it should be, it's believed again. Weights changed in Bambu's app still count, and so does a used-up spool that's put back.
- Which slot is printing comes from `tray_now` in the report's `ams` (with two nozzles, `snow` of each extruder), in `feeding` in `printer/report.rs`. A print notes the spools it used (`fed`) and those whose slot emptied during it (`ran_out`). All of this is from community notes and not yet checked against a real report.
- A project with the status idea moves to in progress (`active` in its `project.json`) once one of its files is printing or has been printed. Made an idea again by hand, it stays one until its next print (`idea_again`).
- Ideas: with the same sync, models in the account's MakerWorld collection called `Ideas` become projects with the status
  idea, their 3MF, cover picture and a `link` in `project.json` (`ideas.rs`). Each is added once: `data/ideas.json` remembers
  them, so renaming or deleting the project, or taking the model out of the collection, changes nothing. "Sync now" on the
  Filament tab does it at once. The 3MF of the designer's default print profile follows once, unless the project already
  has a model: 5 per sync, 3 s apart, and after a failure that one waits an hour, doubling to a day. Bambu blocks
  addresses that ask too fast, so keep it slow.
- Orders: Bambu has no order API, so they are imported by hand. When a spool first shows up with a tag, it takes over a matching
  untagged spool (same material and color) instead of being listed twice.

## How filament looks

- A look (colors, gradient or dual color, finish, glitter, specks, shimmer, see-through, fiber) belongs to a filament,
  not to a spool: `looks` in `library.json`, keyed by brand, material and color name (or the given colors when unnamed).
  It's only there once the owner changed something on a card.
- A spool's `hex` and `clear` stay what the printer, Bambu or the order gave, and recognition goes by them. The page lays
  the look over them in one place (`filament/looks.ts`), and project cards match on the look's first color. and draw that spool.
  Dual color is exactly two colors (more are drawn as a gradient), split in swatches, bars and on boxes. On a spool seen
  face on it's the first color with the second where the light falls, and on a roll in the AMS both are on every
  winding (`filament/paint.ts`, `filament/RollFill.svelte`). A gradient runs straight down a spool.
- What Bambu's list doesn't say is in the page: glitter and speck colors in `filament/shipped.ts`, side by side from a
  color code starting with T, finish and fiber from the material's name. Glow spools glow, more with the lamp off.
- On a card, a listed Bambu filament only offers what the product has (shades and order, plus glitter or specks on those
  that have them). Every other brand, and a Bambu material that isn't listed, offers everything.

## Versions and updates

- **Which version this is** is in `app/dist/version.json`, written with the page (`versionFile` in `vite.config.ts`). `release.sh` stamps the number. Any other build says which release it comes after, and that it isn't one. A release's tag is on `main`, on a merge that `dev` never gets, so the build looks for the `dev` commit it was made from. The demo says the same number (`demoVersion` there), read from the finished page on `main`, and its made-up updates are numbered after it.
- **Checking** (`updates.rs`): GitHub's list of releases, once a day (`check_updates` in `settings.json`, on unless turned off) or with "Check now" in Settings. It's told nothing about the installation. After a failure it waits an hour, doubling to a day. What it found is in `data/updates.json`, and can be deleted.
- **The notice** beside Settings, the notes and the command to update are for the owner only: what a guest gets (`view/guest.rs`) has no `update`. It goes once the notes of that release were opened (`seen`). `INSTALL_DIR` in `.env`, written by `setup.sh`, is the folder in the command.
- Notes are drawn by `lib/notes.ts`, which knows headings, lists, bold, code and links, and leaves the rest as plain text. Never put them in the page as HTML.
- **Installing.** The container can't change its own files, so the page's "Install" only leaves a version number in `updates/ask`. `update.sh`, on the computer, looks the newest release up by itself, prepares it beside the running one, switches, and goes back if it doesn't start. It says how that's going in `updates/status`, which the container can only read. Formats and steps: `specs/012-in-app-updates/contracts/helper.md`.
- **What starts it**: a LaunchAgent (`local.printshop-update`) or a systemd user unit (`printshop-update.path`), made by `setup.sh` when `UPDATES=1`, and also at login, to finish an update that was cut off. `UPDATES=0 ./setup.sh` removes it.
- **When one fails**: the page gives the reason, `updates/update.log` the raw output of the last 5, and `updates/before/` has copies of the data files from before the last 3. Those have secrets in them, and are never put back by themselves.
- **Big releases** (the first number goes up) can't be installed from the page. Neither can anything on a copy that isn't exactly a release, or whose files were changed by hand.
- `update.sh` and `setup.sh --update` come from the release being replaced and the new one, so each has to understand the other: only ever add to the request, the progress and what `--update` does.
- Tests: `tests/update_helper.sh`, on the computer itself, with stand-ins for Docker and GitHub. In the demo, the scenes "Update available" and "Update that fails".
- **Uninstalling** from containers: `uninstall.sh` removes what `setup.sh` of any release added, and only blocks and lines that are to the letter as it writes them. Whatever setup adds from now on has to go there too. Tests: `tests/uninstall.sh`, which takes the blocks from `setup.sh` itself.

## Changing it
- **Trying changes.** The dev demo is the one place the owner tries things: from the git worktree `.claude/worktrees/dev` (local branch `next`, never pushed), `./dev-site.sh` rebuilds it at https://printshop-dev.local and http://localhost:8095, with made-up data, a made-up printer and no server. A fault found in a real installation is reproduced there too. What the demo can't show rests on tests (`./preview.sh` runs a real server with a copy of the data, when working on it calls for one). Once approved: in `~/printshop`, `git merge --ff-only next` and `git push origin dev`.
- **The owner's own printshop** happens to run from `~/printshop` on `dev`; it isn't part of trying anything, though it has a real P2S and can be smoke tested there by looking, without changing its data. It runs straight from the folder, so after `dev` moves there, `npm run build` in `web/` and, if `server/` changed, `./setup.sh` keep it whole. Unfinished work stays out of that folder.
- **Releases**, when the owner asks. If a page in the README's four main screenshots has changed, retake them with `npm run screenshots` in `web/`, look at them, and commit them to `dev` before tagging. Screenshots and documents never get a release of their own: any that miss one wait for the next. It takes them from a fresh build of the demo and needs Xcode or its command line tools. The iPhone Duo ones are taken by hand, only when a folded layout changes. Then in `~/printshop`: `./release.sh X.Y.Z`, then `git push origin vX.Y.Z`, and `git push origin main` once the `images` workflow is done, so that updates download the server instead of compiling it. **A release must contain the finished page**, or new installations have none: the script builds it from `dev` and adds one commit to `main` with everything on `dev` plus `app/dist/`, tagged. So `main` isn't moved by hand, is never merged into `dev`, and `dev` keeps ignoring `app/dist/`. Before pushing, `git ls-tree -r --name-only vX.Y.Z app/dist` should list `index.html` and its `assets`. The pushed tag also starts the `mac` workflow, which drafts the release on GitHub with `printshop.dmg` and its sum in it. Once that's done, and `main` is pushed, publish it with its notes: `gh release edit vX.Y.Z --draft=false --latest --notes-file <file>`, saying what's new, what to know and how to update, in words for people who use printshop. Never publish one without the disk image: the README's download and the Mac app's updates would find nothing. Try the image from a test release first (`./release.sh --test`). Versions are semantic: MAJOR when an update needs the owner to do something or old versions can't read the new data, MINOR for something new, PATCH for fixes.
- The page: in `web/`, run `npm ci` once, then `npm run dev` and open http://localhost:5173. **It uses the real printshop's data, so saving there saves for real.** Set `PRINTSHOP_API` to use another server.
- **`npm run build` deploys the page at once**; reload to see it.
- Checks: `npm run check` and `npm test` in `web/` (`npm run format` fixes the formatting). For the server: `server/check.sh`, which needs only Docker (`server/check.sh format` fixes the formatting), and `compare/visitors.py`, which asks a server on made-up data for everything as the owner, a guest and a stranger. GitHub runs both after each push to `dev`. `compare/update.sh`, run by hand, updates earlier releases to what is in the folder and goes back.
- **Going back to Python**, in an emergency: `git checkout v1.6.6 && ./setup.sh`. It reads the same data. `git checkout main && ./setup.sh` returns to the newest release.
- `server/`, `net/` or `compose.yaml`: run `setup.sh`. A change to both the page and the server: build the page and run it right after each other. It stops before changing anything if there's no built page, and after starting it checks that the page and its files load.
- To edit `library.json` directly, run `docker compose stop` first and `docker compose start` after, or the app will overwrite the edit.
- Logs: `docker compose logs`.

## 3D view

Project cards draw the .3mf or .stl itself with WebGPU, on the device showing the page. It needs https: `PUBLIC_HOST`, or `LOCAL_HTTPS` at home (below). Layer height, walls, infill, plates and colors come from the file, so new files should keep `Metadata/project_settings.config` and `Metadata/model_settings.config` intact. STEP files have no 3D view.

**Which plate.** While a file is printing, every 3D view of it starts with the plate that's on the printer (`plateOf` in `viewer/plates.ts`). A P2S names it in the report's `gcode_file` (`/data/Metadata/plate_2.gcode`, checked on a real one), which `plate_of` in `view/printer.rs` reads. Without that the page goes by the print's name, which Bambu Studio ends with the plate's name, or with `_plate_2` if it has none. If neither says, or several plates have that name, it's the first one. The dev demo's scene "Second plate printing" shows it.

The running print on the desk (`LivePrint.svelte`) fades in over 0.3 s as soon as its first picture is drawn (`onshown`), and gets softer while it does. The file is fetched while WebGPU is being set up. Neither starts before a print is known, so a page without one isn't slowed down. A file over 40 MB, all its plates together, isn't shown there (`MAX_UNASKED` in `viewer/models.ts`, also the limit for the pictures on project cards). The dev demo says how long the part took to show.

## Guests and secret projects

- The Guests button at the bottom of the page makes a named link. Opening it signs that person in to look, never to change anything. Removing the link signs them out at once. `data/auth.json` keeps only a fingerprint of each link.
- `"secret": true` in a project's `project.json` hides it from guests: its files, pictures, saved copies, and the name of the print while it's running. A project whose `project.json` can't be read is hidden from guests too.
- Files made for a project go in that project's folder, so they're covered by its setting. Loose files in 3D Prints are visible to guests.
- The rule is enforced in `routes.rs` and `access.rs`: a route is the owner's unless it says otherwise, and what answers it needs an `Owner`, which only the sign-in check can make. What guests see is a type of its own (`view/guest.rs`, `view/projects.rs`), so a new field isn't shown to them until it's added there.

## Settings
`data/settings.json` (`settings.rs`), changed with the Settings button at the bottom of the page. `setup.sh` asks the first time and writes it. `cost` shows what the filament in each print cost: the grams used from each spool times its `price`, or else times `kg_price`. If a price is missing the cost is left out, and guests never get it. On in the demo. The running-low weight is in the same dialog but is kept in `data/library.json` as `low`.

The same dialog has the choices about looks and movement, which each browser keeps for itself (`web/src/lib/prefs.svelte.ts`). "Reduce motion" (`less`) stops the cats, the rolling carts, cards flying open, the name writing itself, the 3D layers building up and tilt. "No animations" (`none`), offered under it, stops all CSS transitions and animations too. Until it's chosen, the device's own reduce motion setting counts as `none`. Desk clutter, cats and sparkles can each be switched off. Anything new that moves should go by `prefs`, not by the `prefers-reduced-motion` media query.

## Groups
A folder in 3D Prints is a project if it has a model or a part folder (`PARTS` in `folder.rs`, such as `files` and `stl`) in it, no folders at all, or a `project.json` that says something besides `files` or can't be read. Any other folder is a group, and printshop moves what its `project.json` says about files to the projects they're in: owners never edit or remove one to sort their folders. **Convert to group** in a project's card does it with one click, for the folders and pieces in it (`projects/convert.rs`, `partsOf` in `groups.ts`). Inside a project, only a folder with its own `project.json` is a project too. Paths have at most 6 names, and folders with models below that are named on the tab.

A project's `id` is its path. The server knows nothing of groups: `projects/groups.ts` makes them, and their addresses, out of the projects a visitor was sent, so guests can't be told of one with only secrets in it. A group is a drawer with up to three models behind one front (`GroupDrawer.svelte`), and opens as a card with a grid of pictures and names (`Tile.svelte`). The cart stays on the tab and isn't repeated in there. Cards opened from it go on top (`over` in `lib/dialog.svelte.ts`), and Close and Back lead back. A search or a filter shows projects from everywhere, without groups. The switch at the end of that line shows a list instead of the carts, kept by each browser.

**Secret.** What's inside a secret project is secret too. One without a `project.json` that came after a secret project and has the same file is hidden until it has one, since a sync can bring the models first (`hidden` in `projects/moves.rs`).

**Folders that move.** Saves and prints matched by hand go by path, so `data/places.json` remembers where every model was last seen, and `projects/moves.rs` finds it again: `specs/019-nested-projects/contracts/moves.md`.

**Moving on the page** is off until it's turned on in Settings (`move_projects`). It moves the whole folder with one rename, and never onto or into another project.

## Drawer fronts
`glass.ts` draws the fronts of the project drawers as thick glass, with a WebGL shader that knows what's behind them: the drawer and the model, placed where `projects.css` and `photos.css` put them. So a change to where the model sits, `.dw`'s `perspective` or its corners has to be made in both. It redraws only while a drawer moves. Without WebGL the fronts are plain.

## Finishing a spool, and the last grams
A spool that reads 0 g or ran out is asked about on the Filament tab (`FinishRoll.svelte`), but only once the print that used it is over (`in_print`), since the printer's figure is an estimate. Syncing never finishes one, and reopens one only if it was taken out and put back with filament on it.
`moods.ts` says how a spool at or under "On the edge at" (`edge_g` in the settings) behaves on its shelf: it shivers, trembles away from the mouse if it isn't in the print, and at 0 g while still printing gets the golden light (`aura.ts`, a shader). A spool in the AMS never moves. The shiver (`nerves.ts`) is moved frame by frame, because Safari showed the same thing as a CSS animation choppily.
A print that a spool on the edge made it through is a win (`wins` in `data/prints.json`): it's counted in the usage. If the spool even read 0 g (`empty`), its project's drawer says "Contains magic filament" beside a wand, and the opened card says why.
The filament in use leaves the AMS in a PTFE tube (`Tube.svelte`) and takes the nearer side off the desk.
The demo jumps to these moments with `/?scene=` and a name from `web/src/demo/scenarios.ts`; the dev site always shows the buttons.

## Sums in number boxes
Every box for a number has `{@attach sums}` (`lib/sum-box.ts`) and takes a sum like `820-45` on a computer; a new one should have it too. One that starts with a sign counts on from what the box held. It's the browser's own number box until a sign is typed, and only then a text box until it's left. What the box doesn't take stays as typed, marked, and isn't saved. Touch screens have no sums.

## Shelves
The Filament tab's rows are equal spots, as many of about 124 px as the wall is wide (3 at least). `layout.ts` decides what stands where, not the browser's wrapping. **Best fit**, the start, and **Sort by material** keep a shelf for each material; Best fit may bring a later one up into a gap, and does so only where that saves rows or spots over A to Z. **Sort by color**, **Least left first** and **Longest since dried** put every spool on one long shelf, each saying its material. 

The filters are in `filters.ts`. Materials add up; Open, Sealed and Finished take each other's place; Running low narrows. **On the way** is a switch apart: it adds those spools to whatever is shown, going only by material and the search, and no other button touches it. All can be switched off beside it, which leaves only those spools. A press never ends in an empty wall: it releases the earlier picks that would leave it with nothing, the material last, and its number says what it will show. A test walks every combination that can be reached.

## Filament used
The counter beside the tabs, or under the filters where they leave no room (`Counter.svelte`), opens the usage card (`UsageCard.svelte`, `/usage`), and a spool's card says what it was printed into (`SpoolPast.svelte`). `usage.rs` works it out when asked, from `data/history.json`, `data/prints.json` (every print is kept) and `used` in `data/library.json` (what was taken off by hand), so nothing is stored twice. Bambu's split of a print by filament (`amsDetailMapping`) isn't documented: it only counts if it adds up, the log says once what its fields are called, and use that can't be told apart is "Unknown". A print that stopped early counts for the share of its planned time that it ran.
Guests get the figures without costs or secret names, or none at all with "Usage for guests" off (`hide_usage`).

## Secondary views
There's no second level of navigation on any tab. Something with more to it is an object on the page that opens as a big card with its own address, as project drawers and the counter do. Its Close is a cross in the top right corner (`CloseButton.svelte`). On a project's card the name, the bookmark and Close stay in view in a bar (`CardTop.svelte`), and the picture scrolls away under it. Information sits on a card of some sort, not straight on the wall.

## Favorites

Prints worth making again. `"favorite": true` in `project.json`, on the project or on a file under `files`. Loose files are kept in `data/favorites.json` (name and fingerprint), and the mark follows the file if it's moved into a project.
The mark is one ribbon everywhere (`Bookmark.svelte`): an outline to press, filled in, or as cloth folded over the top edge of a drawer or a Favorites card. On a drawer it's part of the front, so it moves with it.

## Equipment

The printer and AMS units (`kind` gear; those in use stand on the Equipment desk, the rest on the "In storage" shelf under it, `arrange` in `setup.ts`), build plates, hotends and spares (the pegboard) live in `data/library.json` under `parts` (`kind`, `name`, `detail`, `qty`, `state` here/ordered/wishlist (sparkles on the pegboard, gear included), `on` = on the printer, `low`). They're imported with the same order reader as filament: `PRODUCTS` in `orders/accessories.rs` is the list of product names it knows, and that's the place to add one it misses. Unknown products are offered with a quantity of 0. Importing an order takes what was bought off the wishlist (`grants` in `parts.rs`).
"Add accessory" (`AddPart.svelte`) offers only the Bambu hardware that fits the printer and its AMS units (`productsFor` in `web/src/equipment/bambu.ts`); the names there must match `PRODUCTS` in `orders/accessories.rs`, so an import and a hand-added one count together. A new hotend, or a spare that differs by printer (`SPECIFIC_SPARES` in `models.rs`), records which printer it was added for (`fits`). Spares are still counted by name. Other brands go through `PartEditor.svelte`.
An AMS that's plugged into the printer is added by itself (`connected` in `parts/ams.rs`): from storage, then one on the way or wished for, then as new. Which model it is comes from the last hex digit of the unit's `info` (`ams_of` in `printer/report.rs`, from Bambu Studio, not documented by Bambu). The desk calls each unit by that model, numbered only to tell two of a kind apart (`unit_names`). `connected` in `library.json` is what was there last, so only a newly connected one changes anything. One added or set up by hand that the printer can't take stays in storage, and setting up a lite takes the boxed units off, and the reverse (`fit_to_printer`).
Nozzles have `size` (mm, as text) and `material`; plates have `surface` (smooth, textured, holographic) and `finish`, a free description used with textured and holographic.

## iPhone Duo and Home Screen
Side by side only when partly folded like a book, stacked when partly folded like a laptop. Flat, either way round, is the standard page. Safari needs the Device Posture and Viewport Segments feature flags on for the two folded layouts.
Home Screen icon: `app/static/icon-*.png` and `app/static/app.webmanifest`, served without sign-in.

## The minimal desk
A second look for the top of the page: one dark card with the print on the left and the spools on the right, without the lamp, tools or cats (`MinimalDesk.svelte`, `styles/minimal.css`). A printer with a rack starts with it and the others with the standard desk, until "Minimal desk" in Settings is changed (`deskFor` in `minimal.ts`); each browser keeps its own choice. Those owners are told once why, in `Whimsy.svelte`. Anything new on the standard desk that says something about the print or the spools has to be on this one too.

## Life on the desk
In `web/src/desk/`: `Tilt` (phone motion moves the light, off until the button on the lamp is tapped), `Clutter` (tools dealt into the empty parts of the desk once per page load, or after 30 minutes away; one moves only if something new needs its spot, and anything new on the desk that's read or used goes in `IN_USE`; add a tool by adding to `TOOLS` in `tools.ts`), and `Cats`, Ari (gray tabby, white mitt) and Wyatt (light orange, fluffy), who take turns (after 12 to 22 s without input, takes something lying at the front or a side). With motion reduced there's no tilt and no cat.

## Pictures and speed
A project's main picture is `photo` in its `project.json` (the file's name inside the project). It's taped to the drawer front. The owner's browser makes a small copy of every project picture, kept in `data/photos/` (safe to delete, they get remade).
Keep it quick: animate only `translate`, `scale`, `rotate` and `opacity`; no `backdrop-filter`; no scaling of anything with a big shadow; nothing on a card moves on hover, since Safari drops the whole card's shadow meanwhile; only the moving piece gets a `view-transition-name`; nothing on `:root` may change every frame.
The one exception is a file unfolding on a project's card, which animates `height` (`web/src/lib/fold.ts`), so that what's below moves along. CSS can do that by itself, but not in Safari, where it opened in one jump. It also keeps room at the end of the card, so closing the last file doesn't move the row that was clicked.

Photos and videos open in the lightbox (`LightboxHost.svelte`), a big print over the desk. `/file/` answers `Range` requests, which Safari needs to play a video. A video's little print is a still made by the owner's browser and kept with the small copies.

The Projects tab shows three rows of drawers to a cart, so 9, 6 or 3 depending on the width (`ROWS` in `web/src/projects/paging.ts`). Blank drawers that don't open fill a cart that has fewer. The old cart rolls off in 0.3 s and the next takes 1 s to roll in (`Cart.svelte`).

Everything that opens over the page has an entry in the browser's history (`lib/back.ts`), so Back closes it. An entry says how many things were open with it, because a card that opens as another closes can lose its own. An open project or group is in the address (`/projects/<its path>`, with dashes for spaces), which works as a link. The tabs are `/`, `/equipment` and `/projects`, and `/usage` opens the usage card (`lib/address.ts`, and `is_page` in `page.rs`).

## Printer hours and maintenance
`care.rs`. Past prints are read from the Bambu account (`/v1/user-service/my/tasks`, read-only) into `data/history.json` and joined with printshop's own log. Each model's jobs are in `models/jobs.rs`; what's been done is in `data/care.json`, along with the printer's own `care` counters (first and latest seen; what they count isn't documented). The X/Y and Z intervals are Bambu's for the P2S and depend on hours printed a day.

**The hours on the printer's screen.** The printer doesn't report its total, so the owner can type it at the end of setting up a new printer, or in Settings (`/api/setup/printer/hours`, `web/src/setup/hours.ts`). Setup says how many hours it found, or that past prints are still coming in (`cloud.reading`). It's kept with the moment it was entered, in `readings` in `data/care.json`, and hours printed is then that number plus what was printed after it. Older prints that come in later so never count twice. A reading is one machine's, told by its serial number; only while that isn't known it goes by printshop's id and the model (`find_reading`). Only the total looks at it, and a job by hours that was never logged, such as the H3C's air filter: not this month, the number of prints, filament, or any other upkeep. The page also gets `known`, the hours of the prints themselves; guests don't. Where each model's screen shows its total is in `help.hours` in `models.ts`, from Bambu's screen guides.

**Pieces.** Every model file in a project is in one piece. `part` in `project.json` says which, and wins. Without it, `group` in `projects/names.rs` puts files together only when their names clearly match: the same apart from version numbers, sizes, printers and materials at the end, or one whole name followed only by such words or ones like `final` and `supports`. In doubt a file is a piece of its own, since joining two takes two clicks and a wrong group hides what's there. Sorting never hides or refuses a file, and printshop never writes a guess down. A choice on the page (`/api/project/piece`) writes `part` for every file of the pieces it touches, so that none of them moves when another file comes or goes.

**The one to print.** The owner can mark one file of a piece (`current`); it's listed first. printshop never marks one itself. If two are marked, by hand or since two pieces became one, the newer file has it. A file's differences (`changes`) are with the file before it by date in its piece, which they name.

The model inside a drawer is the file with `"drawer": true` in `files`; otherwise the one that stands for the newest piece (`front`: the one marked to print, or else the newest that didn't fail). It's chosen once for the project, under "In the drawer" in its dialog. A model with no picture inside gets one drawn by the page (`previews.ts`), kept in `data/thumbs/`.
The green paw print in the front corner of the desk drops a treat (`Cats.treat`), and both cats go for it.
Anything that moves on the desk needs a real width and height, a painted-in or separate shadow, and only `transform` changes: Safari leaves trails otherwise.
The paws are driven by springs (`Paw`): `cats.svelte.ts` sets goals (position, height, wrist) and the drawing bends one painted arm at the wrist, so change timing in the script, not in paths.
On an iPhone Duo the home screen app has a column (84 points) down the right for the clock, signal and battery. `--sr` holds its width: backgrounds may run under it, content and cards may not.
