# Architecture

printshop is a filament and project desk for Bambu Lab owners: what filament you have, what's loaded in the printer, the
printer's parts and upkeep, and your 3D projects. It's one small Rust server and one Svelte 5 page, in Docker, on a
computer at home. There's no database, no web framework on the server and no router library on the page.

This guide assumes you know TypeScript and remember Aurelia, but don't know this code or Rust.

- **Citations** of the page look like [web/src/main.ts:1-10](web/src/main.ts#L1-L10) and link to the line. They describe commit
  `03453a4`; line numbers will drift as the code changes. Those of the server link to the file, such as
  [server/printshop/src/main.rs](server/printshop/src/main.rs), and name what to look for.
- **The server was Python** up to 1.6.6. That one is on the branch `python`.
- **Aurelia comparisons** mean Aurelia 1. They come from general knowledge, so they have no citation.

## The big picture

```mermaid
flowchart LR
  printer["Bambu printer"] -- "MQTT, port 8883" --> server
  cloud["Bambu account"] -- "HTTPS, every 15 min" --> server
  folder["3D Prints folder (iCloud)"] <--> server
  server["Rust server"] <--> data["JSON files in data/"]
  page["Svelte page in the browser"] -- "polls and posts JSON" --> caddy["Caddy"]
  caddy --> server
  server -- "asks for a version" --> updater["update.sh, on the computer"]
  updater -- "replaces and restarts" --> server
```

Three rules shape the design:

1. **It reads from the printer and Bambu, and never changes them**. What can be sent to a printer is a closed list:
   log in, subscribe, ask for a status report, and ping ([server/printshop/src/mqtt.rs](server/printshop/src/mqtt.rs)).
2. **Plain files are the database**, each replaced in one step so a power cut can't leave half a file
   ([server/printshop/src/files.rs](server/printshop/src/files.rs)).
3. **The server is boxed in.** It can answer visitors, reach the internet and reach a printer at home, and nothing else
   ([net/rules.sh:1-4](net/rules.sh#L1-L4)).

## File structure

### Server (`server/`, Rust)

It's two packages. `rules` decides things, such as which of two weights to believe. It can't reach files, the network or the
clock: it's handed the time, and returns what should be saved or done. `printshop` is the program around it.

| File in [server/rules/src](server/rules/src) | What it does |
| --- | --- |
| [shop.rs](server/rules/src/shop.rs) | Everything that's shared, and the only place where it changes |
| [view/](server/rules/src/view/state.rs) | Puts together what the page shows, and the smaller version for guests |
| [printer/report.rs](server/rules/src/printer/report.rs), [printers.rs](server/rules/src/printers.rs) | What a printer last said, and the list of printers |
| [spools.rs](server/rules/src/spools.rs), [spools/sync.rs](server/rules/src/spools/sync.rs) | The spools, and matching them with the printer and cloud |
| `parts.rs`, `care.rs`, `models.rs` | Parts, upkeep, and what differs between printer models |
| `projects.rs`, `prints.rs`, `usage.rs` | The 3D Prints folder, print history, and filament used |
| `orders.rs`, `orders/` | Reads an order from text |

| File in [server/printshop/src](server/printshop/src) | What it does |
| --- | --- |
| [main.rs](server/printshop/src/main.rs) | Starts the threads, then serves |
| [routes.rs](server/printshop/src/routes.rs), [access.rs](server/printshop/src/access.rs) | Who may ask for what, and which function answers |
| [shared.rs](server/printshop/src/shared.rs), [files.rs](server/printshop/src/files.rs) | The one lock, and the data files |
| [follow.rs](server/printshop/src/follow.rs), `connection.rs`, `mqtt.rs` | Follows each printer live |
| [bambu.rs](server/printshop/src/bambu.rs) | Reads the Bambu account |
| `folder.rs`, `saves.rs`, `threemf.rs`, `pictures.rs` | The 3D Prints folder, saved copies, reading 3MF files |
| `order_text.rs` | Gets the text out of a screenshot or PDF |
| [sign_in.rs](server/printshop/src/sign_in.rs) | Passkeys and guest links |
| [updates.rs](server/printshop/src/updates.rs) | Which version this is, newer releases, and asking `update.sh` to install one |

Every package it uses is in [server/PACKAGES.md](server/PACKAGES.md), with the reason.

### Page (`web/src/`, Svelte 5 and TypeScript)

| Folder or file | What it does |
| --- | --- |
| [web/src/main.ts](web/src/main.ts#L1-L10) | Loads styles and mounts the app |
| [web/src/App.svelte](web/src/App.svelte#L116-L164) | The layout: desk, printer, three tabs |
| [web/src/store.svelte.ts](web/src/store.svelte.ts#L19-L36) | The latest data from the server |
| [web/src/lib/api.ts](web/src/lib/api.ts#L24-L46) | Every request to the server |
| `desk/` | The desk, lamp, tools and cats |
| `printer/`, `filament/`, `equipment/`, `projects/` | The printer panel and the three tabs |
| `viewer/` | The 3D view (WebGPU) |
| `orders/`, `setup/`, `guests/`, `shell/` | Order import, setup wizard, guest links, header and tabs |
| `demo/` | A stand-in server with made-up data, for the live demo |

### Running it

[compose.yaml](compose.yaml#L1-L51) starts two containers. `net` owns the network and the firewall, and publishes one port
to this computer only ([compose.yaml:13-14](compose.yaml#L13-L14)). `printshop` runs the server inside that network, as a
normal user on a read-only file system ([compose.yaml:22-23](compose.yaml#L22-L23),
[compose.yaml:41-45](compose.yaml#L41-L45)). Caddy, outside Docker, serves it to other devices.

The image is the compiled server plus two things: Tesseract for screenshots and pdftotext for PDFs
([server/Dockerfile](server/Dockerfile)). The page is built by Vite into `app/dist`, which the server serves
([web/vite.config.ts:36-41](web/vite.config.ts#L36-L41)).

[update.sh](update.sh) runs outside Docker, as the owner's user, only when the page has asked for an update. The server can leave
it a version number and read how it's going, and nothing more. The script looks up the release by itself, and goes back to the
old version if the new one doesn't start.

**The Mac app** ([mac/](mac/)) runs the same server without containers or Caddy. A login item starts it under a macOS sandbox
profile ([mac/Agent.swift](mac/Agent.swift)), which is looser than the containers; the README says how. Vision and PDFKit read
orders there, the server itself turns away addresses from outside home, and the app does what `update.sh` does
([mac/Update.swift](mac/Update.swift)).

## Startup

### The server

`serve` reads the data files, then starts a thread for each source: the project folder scanner, each printer, the Bambu
account and the check for updates ([server/printshop/src/main.rs](server/printshop/src/main.rs)). The main thread then runs the web server, with a thread for each
request ([server/printshop/src/web.rs](server/printshop/src/web.rs)).

All of them share one `Shop`, behind one lock ([server/printshop/src/shared.rs](server/printshop/src/shared.rs)). Whoever wants to change something hands it an `Event`, such
as "this printer reported". `Shop::apply` changes what follows from that and returns `Effects`: which files to save, and what to
do afterwards. The files are saved before the lock is let go. Anything slow happens after. It's close to a Redux store, with
saving built in.

### The page

[web/src/main.ts:6-10](web/src/main.ts#L6-L10) loads a `Temporal` stand-in if the browser lacks it, paints the textures
and calls `mount(App)`, which is close to `aurelia.setRoot()`. `App` then loads the color catalog, the state and the
projects, and starts its timers ([web/src/App.svelte:50-61](web/src/App.svelte#L50-L61)).

## Data flow

### Server to page: polling

There are no WebSockets. The page asks for `/api/state` every 5 seconds and `/api/projects` every 8
([web/src/App.svelte:26](web/src/App.svelte#L26)). While hidden it stops, except once a minute during a print, so the
browser tab's title stays current ([web/src/App.svelte:55-59](web/src/App.svelte#L55-L59),
[web/src/App.svelte:72-75](web/src/App.svelte#L72-L75)). The projects list is large, so the page sends the revision it has
and gets `{"same": true}` if nothing changed ([server/printshop/src/files_out.rs](server/printshop/src/files_out.rs)).

### Page to server: one POST per change

`post()` sends JSON with an `X-Printshop` header that other websites can't send
([web/src/lib/api.ts:3-4](web/src/lib/api.ts#L3-L4), [web/src/lib/api.ts:29-36](web/src/lib/api.ts#L29-L36)). The server
looks the path up in a table ([server/printshop/src/routes.rs](server/printshop/src/routes.rs)). The page then
loads the state again instead of updating its own copy.

### Printer to library

```mermaid
flowchart TD
  report["MQTT report"] --> merge["Known::add: add it to what's known"]
  merge --> care["Upkeep counters"]
  merge --> spools["spools/sync: update tagged spools"]
  merge --> prints["Print log: start or finish a print"]
  spools --> library["library.json"]
  prints --> log["prints.json"]
```

- **Connecting.** printshop speaks just enough MQTT itself, with no library for it ([server/printshop/src/mqtt.rs](server/printshop/src/mqtt.rs)). The printer's
  certificate is self-issued, so its fingerprint is saved on first connect and checked before the access code is sent
  ([server/printshop/src/connection.rs](server/printshop/src/connection.rs)).
- **Merging.** Later reports hold only what changed, so each is merged into what's known ([server/rules/src/printer/report.rs](server/rules/src/printer/report.rs)). Some
  models need care here: a tray that sends only its id isn't necessarily empty.
- **Passing it on.** `Shop::reported` hands each report to upkeep, the spools and the print log ([server/rules/src/shop/report.rs](server/rules/src/shop/report.rs)).
- **Failing.** A wrong access code waits 5 minutes, an unreachable printer 15 seconds, and a report it can't understand a
  minute ([server/printshop/src/follow.rs](server/printshop/src/follow.rs)).

### Bambu account to library

Every 15 minutes, or on "Sync now", it copies the filament library, then past prints and the Ideas collection
([server/printshop/src/bambu.rs](server/printshop/src/bambu.rs)). A failure in the last two doesn't spoil the first. The API is Bambu's unofficial one.

### One spool, three sources

A spool can be typed in or imported from an order, seen in the AMS by its tag, and listed in Bambu's account.
`twin_of` decides that these are one spool, and `take_reading` decides whose weight to believe ([server/rules/src/spools/sync.rs](server/rules/src/spools/sync.rs)). A weight you measured stays, and only later
use is subtracted from it.

## Where state lives

| State | Where | Notes |
| --- | --- | --- |
| Spools, parts, slot picks | `data/library.json` | Behind a lock; a daily backup, 30 kept ([files.rs](server/printshop/src/files.rs)) |
| Printer connections | `data/printer.json` | Written by the setup wizard; the first at the top, others under `more` |
| What the printer last said | Memory only | `Following.known` ([following.rs](server/rules/src/printers/following.rs)) |
| Print history | `data/prints.json` | [prints.rs](server/rules/src/prints.rs) |
| Projects | The files themselves, and a `project.json` in each folder | printshop edits `project.json`, but never deletes or saves over your files |
| Old versions of models | `data/saves/` | Named by contents; 15 per file, 2 GB in all ([projects.rs](server/rules/src/projects.rs)) |
| Passkeys and sessions | `data/auth.json` | Public keys and token fingerprints only ([sign_ins.rs](server/rules/src/sign_ins.rs)) |
| Server data in the page | `shop` in the store | Replaced whole on each load |
| What you're typing or filtering | Inside each component | For example [Filament.svelte:14-19](web/src/filament/Filament.svelte#L14-L19) |

A damaged file is renamed rather than replaced, so it can be repaired by hand
([server/printshop/src/files.rs](server/printshop/src/files.rs)). The library is the exception: the server won't start with a damaged one (`File::damaged` in
[server/rules/src/shop.rs](server/rules/src/shop.rs)).

### Svelte 5 in this project

- **`$state`** makes a variable reactive. Aurelia observes whatever you bind; Svelte asks you to opt in.
- **`$state.raw`** is reactive only when the whole value is replaced. The store uses it for server data, which is never
  edited in place ([web/src/store.svelte.ts:19-25](web/src/store.svelte.ts#L19-L25)).
- **`$derived`** is a computed value, like a getter with `@computedFrom`, but the dependencies are found for you
  ([web/src/filament/Filament.svelte:21-32](web/src/filament/Filament.svelte#L21-L32)).
- **`$effect`** runs when what it read changes. Here it mostly pushes state into things Svelte doesn't manage, such as
  the tab's title or the desk's canvas ([web/src/desk/Desk.svelte:38-42](web/src/desk/Desk.svelte#L38-L42)).
- **A class with `$state` fields** in a `.svelte.ts` file is the store: `shop` is one shared instance, like a singleton
  view-model ([web/src/store.svelte.ts:19-36](web/src/store.svelte.ts#L19-L36)).
- **`$props`** is Aurelia's `@bindable`, and `{@render children()}` is `<slot>`
  ([web/src/desk/Desk.svelte:15](web/src/desk/Desk.svelte#L15), [web/src/desk/Desk.svelte:125](web/src/desk/Desk.svelte#L125)).

## One interaction, end to end: weighing a spool

You put a spool on a kitchen scale and type what it reads.

1. **Pick it up.** A click on the shelf calls `pickUp` ([web/src/filament/Shelf.svelte:44](web/src/filament/Shelf.svelte#L44)),
   which animates the picture into a card and opens it
   ([web/src/filament/pick-up.svelte.ts:22-37](web/src/filament/pick-up.svelte.ts#L22-L37)).
2. **Type the weight.** `bind:value` fills `onScale`, and `$derived` subtracts the empty spool's weight and words the hint
   ([web/src/filament/SpoolCard.svelte:46-56](web/src/filament/SpoolCard.svelte#L46-L56)).
3. **Submit.** `weigh` refuses an impossible weight, then calls `quick`
   ([web/src/filament/SpoolCard.svelte:109-113](web/src/filament/SpoolCard.svelte#L109-L113)).
4. **Send.** It posts `{id, left, tare}` to `/api/spool`
   ([web/src/filament/SpoolCard.svelte:77-91](web/src/filament/SpoolCard.svelte#L77-L91)).
5. **Check who's asking.** The server checks the host, the header and, from outside, the origin and the sign-in. Guests
   stop here ([server/printshop/src/access.rs](server/printshop/src/access.rs)).
6. **Change the library.** A rejected value leaves the spool alone. A changed `left` marks the spool as weighed today
   ([server/rules/src/spools/edit.rs](server/rules/src/spools/edit.rs)), and the file is saved.
7. **Refresh.** The page loads the state again. The store's data is replaced, derived values follow, and the shelf redraws
   ([web/src/store.svelte.ts:38-46](web/src/store.svelte.ts#L38-L46)).
8. **If it failed,** `Saver` shows the server's message on the card
   ([web/src/lib/save.svelte.ts:10-24](web/src/lib/save.svelte.ts#L10-L24)).
9. **Later,** the printer and cloud keep reporting their own estimates. Because the spool was weighed, only what they say
   has been used since comes off ([server/rules/src/spools/sync.rs](server/rules/src/spools/sync.rs)).

## The two graphics parts

**The desk** is WebGL 2, redrawn only when the light or the size changes
([web/src/desk/scene.ts:1-2](web/src/desk/scene.ts#L1-L2), [web/src/desk/scene.ts:27](web/src/desk/scene.ts#L27)).

**The 3D view** is WebGPU, written by hand, with no 3D library:

1. The file is downloaded, and kept in the browser's cache under a name made from its contents
   ([web/src/viewer/models.ts:68-80](web/src/viewer/models.ts#L68-L80)).
2. A web worker unzips and reads the 3MF or STL, so the page stays responsive
   ([web/src/viewer/reader.worker.ts:457-468](web/src/viewer/reader.worker.ts#L457-L468)).
3. One graphics device is shared by every view ([web/src/viewer/gpu.ts:144-169](web/src/viewer/gpu.ts#L144-L169)).
4. Each view draws a quick frame while something moves, then averages many slightly different ones into a soft final
   picture, then rests ([web/src/viewer/view.ts:1-2](web/src/viewer/view.ts#L1-L2)).
5. Compute shaders work out where walls and infill are on the layer you cut to
   ([web/src/viewer/view.ts:486-500](web/src/viewer/view.ts#L486-L500)).

WebGPU needs https, so without it there is no 3D view ([web/src/viewer/gpu.ts:9-10](web/src/viewer/gpu.ts#L9-L10)).

## Security

| Visitor | How they're known | What they can do |
| --- | --- | --- |
| Owner at home | The request didn't come through the public address (with one set up, `printshop.local` redirects there) | Everything |
| Owner away | A passkey, checked with Face ID or Touch ID | Everything |
| Guest | A named link you made | Look only, with prices, notes and secret print names removed |
| Anyone else | | The sign-in page |

The roles are decided in [server/printshop/src/access.rs](server/printshop/src/access.rs). A route is the owner's unless it says otherwise, and what answers it needs an
`Owner`, a value that only that file can make, so forgetting the check doesn't compile. What a guest is shown is a type of its
own ([server/rules/src/view/guest.rs](server/rules/src/view/guest.rs)): a new field isn't in it until somebody adds it. A passkey can only be added with a one-time
link made on the server ([server/printshop/src/sign_in.rs](server/printshop/src/sign_in.rs)). The server also refuses host names it doesn't know, so another website can't reach
it through your browser.

## The live demo

The demo is the real page with `window.fetch` replaced by a stand-in that answers from made-up data
([web/src/demo/main.ts:6-7](web/src/demo/main.ts#L6-L7), [web/src/demo/server.ts:1-2](web/src/demo/server.ts#L1-L2)). It's
a static site, built by the same Vite config with a different entry
([web/vite.config.ts:21-27](web/vite.config.ts#L21-L27)).

## Fragile, non-idiomatic, or untested

These come from reading the code; I haven't reproduced them.

### Fragile

- **Two descriptions of one thing, kept in step by hand.** The demo's stand-in and the real server
  ([web/src/demo/server.ts:1-2](web/src/demo/server.ts#L1-L2)); the uniform offsets and the shader's struct
  ([web/src/viewer/view.ts:43-44](web/src/viewer/view.ts#L43-L44)).
- **At home, the network is the lock.** Whoever can reach printshop without the public address is the owner
  ([server/printshop/src/access.rs](server/printshop/src/access.rs)). That relies on the port being local only and on Caddy
  letting in only the home network.
- **Bambu can change things.** The cloud API is unofficial, and the printer's reports are undocumented here. A surprise
  shows as an error instead of stopping the page
  (`AFTER_CONFUSION` in [server/printshop/src/follow.rs](server/printshop/src/follow.rs)).
- **The weight rules are subtle.** `take_reading` has several cases about which source is newer
  ([server/rules/src/spools/sync.rs](server/rules/src/spools/sync.rs)). Change it with its tests.
- **A failed catalog load isn't retried** until the page is reloaded
  ([web/src/store.svelte.ts:60-62](web/src/store.svelte.ts#L60-L62), [web/src/App.svelte:52](web/src/App.svelte#L52)).

### Non-idiomatic

- **Polling and full replacement** rather than pushing changes. It's simple, and enough for one household.
- **Hand-written MQTT and a hand-written web server** where a library would be usual, and zip reading in the page. It keeps
  dependencies few, and the code is yours to maintain.
- **Reaching into the DOM** with `querySelector` for animations
  ([web/src/filament/pick-up.svelte.ts:24-27](web/src/filament/pick-up.svelte.ts#L24-L27)).
- **Two graphics systems,** WebGL 2 for the desk and WebGPU for models.

### Untested

Each push to `dev` is checked by GitHub: the server's tests, what each kind of visitor gets on made-up data
([compare/visitors.py](compare/visitors.py)), and that the Mac app builds and keeps its rules ([mac/check.sh](mac/check.sh)). Not
covered:

- **Components.** The page's tests are for plain modules; none mounts a Svelte component
  ([web/vite.config.ts:42](web/vite.config.ts#L42)).
- **Drawing.** The desk, the cats and the shaders are checked by eye.
- **Most hardware.** Only a P2S with an AMS 2 Pro has been tried for real; other printers and AMS units are marked beta. Two
  real printers at once haven't been tried.
- **The Mac app's windows**, its login item and its updates. They're tried by hand with a test copy.
- **The page in CI.** Its tests run only when someone runs them.
