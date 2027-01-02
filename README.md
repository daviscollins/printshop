<h1 align="center">
  <a href="https://printshop.daviscollins.com"><img src="docs/logo.svg" alt="printshop" width="420"></a>
</h1>

<p align="center"><b><a href="https://printshop.daviscollins.com">Try the live demo</a></b>, with made-up data. The 3D view needs a browser with WebGPU.<br>Setting up your own? Here's <a href="#what-you-need-to-set-it-up">what you need</a>.</p>

Self-hosted filament, project and print tracker for Bambu Lab printers.

## Keep printing the way you do now

Scan a spool, load the AMS, start a print, save a file. printshop picks it up from there, and the desk comes alive.

| What you already do | What printshop does with it |
| --- | --- |
| **Order from Bambu**, and get a receipt | Drop in a screenshot of it, the email or a PDF. After a quick check, the filament and accessories in it are on the way. |
| **Scan a new spool** in Bambu Handy | It appears on the shelf with its color, material and weight. If it was on order, it's marked as arrived. |
| **Load it** into the AMS | It shows in its slot on the desk. A sealed spool is marked open. |
| **Print**, from Bambu Studio, Handy or the printer | The print shows live on the desk. The spools it uses go down, it joins the history, and its hours count toward maintenance. |
| **Use up a roll** | Once the print is over, it asks if the roll is finished, then says how many more like it you have or have coming. |
| **Save a file** in your prints folder | It shows up in its project, in 3D if it's a `.3mf` or `.stl`. Every new folder is a project, and earlier saves are kept. |
| **Print one of those files** | The print is listed under the file, and a project that was only an idea moves to in progress. |
| **Save a model** to a MakerWorld collection named `Ideas` | It becomes a project, with its picture and link. |

First you connect your printer and Bambu account and choose the folder. After that, a few things still take a hand:

- **Receipts** are yours to add, since Bambu has no way for printshop to look orders up. They have to be from Bambu's own store.
- **A scanned spool** can take 15 minutes to appear, which is how often Bambu's account is read. "Sync now" does it at once.
- **Spools without Bambu's tag** may need to be picked for their slot, and their weight only follows along if they're in Bambu's Filament Manager.
- **Most accessories** on the way take a click when they arrive.
- **Prints are matched to files by name.** One that can't be matched is assigned by hand.

### Next to other trackers

Many ask for more by hand. [Spoolman](https://github.com/Donkie/Spoolman), one of the most popular, has you add each spool yourself, with a database of filaments to pick from, and needs an add-on to count what a Bambu printer uses.

Some are largely automatic too: [Bambuddy](https://github.com/maziggy/bambuddy) and [SimplyPrint](https://simplyprint.io) can add a Bambu spool when the AMS reads its tag, and count down what each print uses. printshop starts earlier, with the receipt and the scan in Bambu Handy, so a roll is on your shelf before it's ever loaded.

## What's in it

- **Filament.** Every spool and how much is left. A counter opens to what was used each month and on which projects, and a roll that's nearly gone gets nervous.
- **Equipment.** Build plates, hotends and spares, plus maintenance that comes due by printing hours.
- **Several printers.** Each gets a desk of its own, with its AMS, print, equipment and upkeep. They share your filament and projects, and an accessory shows at every printer it fits.
- **Projects.** A folder of `.3mf` and `.stl` files, sorted into the pieces each project is made of, with what differs between files of the same piece. Projects can be sorted into folders. Models open in 3D, layer by layer.
- **Sign-in.** Passkeys for the owner, and named links for guests, who can look but not change anything.

| | |
| --- | --- |
| <a href="docs/screenshots/filament.jpg"><img src="docs/screenshots/filament.jpg" alt="The desk, with the spools loaded in the AMS and the print that's running"></a> | <a href="docs/screenshots/equipment.jpg"><img src="docs/screenshots/equipment.jpg" alt="The printer and AMS units on a desk, with hours printed and maintenance"></a> |
| <a href="docs/screenshots/projects.jpg"><img src="docs/screenshots/projects.jpg" alt="Projects as drawers in a cart, each with a photo and its 3D model"></a> | <a href="docs/screenshots/project.jpg"><img src="docs/screenshots/project.jpg" alt="A project opened to its 3D view, with a layer slider and filament colors"></a> |

## What you need to set it up

### Before you start

**A computer that stays on**, on the same network as the printer, with [Docker](https://www.docker.com). On a Mac, also install [Caddy](https://caddyserver.com) with Homebrew.

**A supported printer with an AMS:**

| | Tried on real hardware | Beta |
| --- | --- | --- |
| **Printer** | P2S | X2D, H3C, P3C, P1S, A1, A1 mini |
| **AMS** | AMS 2 Pro | The one built into an H3C or P3C, AMS, AMS HT, AMS lite (A1 and A1 mini only) |

**Your Bambu account's email and inbox.** Bambu emails a sign-in code. Authenticator apps aren't supported yet.

**Your printer's details**, for the setup wizard:

| | P2S, X2D, H3C, P3C, A1, A1 mini | P1S |
| --- | --- | --- |
| **IP address** | Settings, on the LAN Only page | The screen, under WLAN |
| **Access code** | Same page | Same place |
| **Serial number** | Device Information, or the printer's label | The QR code sticker inside the printer |

For more than one printer, add the others under Settings. This hasn't been tried with two real ones yet.

If your printer was in use before printshop, type the total hours from its screen when setup asks, or later in Settings. The hour meter counts on from there.

Reserve the IP address in your router. Leave LAN Only off. An A1 or A1 mini might need it on (untried), which stops Bambu Handy watching from away.

**Optional:**

- **A projects folder**, holding one folder per project, sorted into folders of folders if you like. On a Mac, `3D Prints` in iCloud Drive is found by itself; for another, run setup with `PRINTS=/path/to/folder`.
- **A domain name** pointing to the computer, ports 80 and 443 reachable, to use printshop from anywhere with a passkey and invite guests.

### Install

```sh
git clone https://github.com/daviscollins/printshop.git
cd printshop
./setup.sh       # with a domain: PUBLIC_HOST=printshop.example.com ./setup.sh
```

Setup downloads printshop's two Docker images, made for Intel and ARM, and builds them on the computer if it can't.

This gets the latest release, with the page already built. Then open http://printshop.local on a Mac, or http://localhost:8098 elsewhere. Settings, at the bottom of the page, changes your printers, Bambu account and whether print costs show.

### Update

In the same folder:

```sh
git pull
./setup.sh
```

This brings the new page and server together, and keeps your data and the choices you made in setup.

printshop looks for a new release once a day and says "Update available" at the bottom of the page, with what's new. You can turn that off in Settings.

Setup asks once whether you want to install updates from the page too. If you do, you click Install there, and a small script on the computer does the rest. It goes back to the version you had if the new one doesn't start. A release that needs something from you still has to be installed by hand. Change your answer with `UPDATES=1 ./setup.sh` or `UPDATES=0 ./setup.sh`. This works on a Mac, and on Linux with systemd (beta).

### The 3D view on your other devices

3D needs https. Without a domain it works only on the computer itself, unless you turn on https at home (Mac only):

```sh
LOCAL_HTTPS=1 ./setup.sh
```

Then visit http://printshop.local/https on each device to trust printshop's certificate, once. It only works for `printshop.local`, and its key never leaves the computer.

### Open project files in Bambu Studio
On a Mac, a project's file can open in Bambu Studio itself instead of as a downloaded copy, so that saving changes the file in
the project. That takes a small helper app on that Mac, with macOS 13 or later and the projects folder on it. Copy the command
from printshop's Settings page and paste it into Terminal:

```bash
curl -fsSL https://github.com/daviscollins/printshop/releases/latest/download/install-helper.sh | bash -s -- http://printshop.local
```

To uninstall it, open printshop Helper from the Applications folder in your home folder. It's one app, and nothing else of it
stays on the Mac.

### Using your own reverse proxy

On anything but a Mac, other devices need your own reverse proxy.

> [!WARNING]
> **If it's reachable from the internet, set `PUBLIC_HOST` and have it send `X-Printshop-Public: 1`.** printshop asks for a passkey only on requests with that header or name, and treats all others as you, at home.

### Help get hardware out of beta

Have beta hardware? Try it and [open an issue](https://github.com/daviscollins/printshop/issues) saying what did and didn't work: connecting (on an A1, did it need LAN Only?), loaded spools and how much is left, a whole print, and the maintenance list. If you have two printers, say whether each one's spools and prints stay apart. Leave out your access code and serial number. More printers are coming.

## What's modern about it

- **3D on WebGPU.** Compute shaders smooth the shading and work out walls and infill for any layer you cut to. Files are unzipped and read in a worker, with no 3D or zip library.
- **A desk that's really lit.** WebGL shaders draw the wood and the mat, and everything on them casts a shadow away from a lamp you can move. On a phone, tilting it shifts the light.
- **Layouts for the iPhone Duo's poses.** Folded like a book, it shows two pages side by side; folded like a laptop, one above the other. This needs Safari's Device Posture and Viewport Segments feature flags turned on.
- **The browser instead of packages.** View transitions, anchor positioning, popovers, container queries, scroll-driven animations and `Temporal`. Besides Svelte, the page's only package is a `Temporal` polyfill, loaded where it's missing.

### On an iPhone Duo

Added to the Home Screen, it opens as an app and fills the screen.

<p align="center">
  <a href="docs/screenshots/duo-book.jpg"><img src="docs/screenshots/duo-book.jpg" alt="Folded like a book: the desk on the left page, the shelves on the right" width="49%"></a>
  <a href="docs/screenshots/duo-open.jpg"><img src="docs/screenshots/duo-open.jpg" alt="Open flat, sideways: the desk above the shelves" width="49%"></a>
</p>
<p align="center">
  <a href="docs/screenshots/duo-laptop.jpg"><img src="docs/screenshots/duo-laptop.jpg" alt="Folded like a laptop: the shelves standing up at the back, the desk lying flat in front" width="32%"></a>
  <a href="docs/screenshots/duo-open-tall.jpg"><img src="docs/screenshots/duo-open-tall.jpg" alt="Open flat, upright: the desk fills the screen" width="32%"></a>
  <a href="docs/screenshots/duo-closed.jpg"><img src="docs/screenshots/duo-closed.jpg" alt="Closed: the desk on the outer screen" width="32%"></a>
</p>

Top: folded like a book, and open. Bottom: folded like a laptop, open upright, and closed.

## How it's built

| | |
| --- | --- |
| [`web/`](web) | The page: Svelte 5 and TypeScript, built with Vite. |
| [`server/`](server) | The server, in Rust. [`PACKAGES.md`](server/PACKAGES.md) says what each package is for. |
| [`compare/`](compare) | Checks what guests and strangers can see, and updates from earlier releases, on made-up data. |
| [`compose.yaml`](compose.yaml) | The server's container: read-only, without any privileges. |
| [`net/`](net) | Its firewall: on the local network it can reach only the printer's port. |

There's no database and no framework on the server. It's made for a single owner, and its data is a few JSON files that are easy to read, back up and fix by hand.

The server watches the printer over the local network (MQTT) and only ever reads from it. The page asks the server for its state every few seconds, and changes go to small JSON endpoints, all listed in [`routes.rs`](server/printshop/src/routes.rs). What the server sends is described in [`types.ts`](web/src/types.ts).

A few places to start reading:

- [`server/rules/src/spools/sync.rs`](server/rules/src/spools/sync.rs) decides which spool is which when the printer, Bambu and the owner each know something different.
- [`server/rules/src/orders.rs`](server/rules/src/orders.rs) turns the text of an order, often misread from a screenshot, into spools and parts.
- [`web/src/App.svelte`](web/src/App.svelte) puts the page together.
- [`web/src/viewer/`](web/src/viewer) reads 3MF files in a worker and draws them.

## Working on it

Work from `dev`. Only releases have the built page in them, so on `dev` you build it yourself, with Node 22.12 or later:

```sh
git switch dev
cd web
npm ci
npm run dev      # http://localhost:5173, with the data of the printshop at PRINTSHOP_API
npm run check    # types and formatting
npm test
npm run build    # writes app/dist, which the server serves right away
```

`main` is the latest release with its page built, tagged with its [semantic version](https://semver.org), and [Releases](https://github.com/daviscollins/printshop/releases) says what changed in each; work in progress is on `dev`.

To try a change to the server or the page without touching a running printshop, `./preview.sh` starts a second one at http://localhost:8097, with a copy of your data.

The server is checked inside Docker, so there's nothing to install:

```sh
server/check.sh      # formatting, mistakes, tests and known problems in packages
compare/run.py       # the whole server, on made-up data, against the earlier one in Python
```

### The demo

The same page with made-up data and no server, for any static host. Changes last until the page is reloaded.

```sh
cd web
npm run dev:demo     # http://localhost:5173
npm run build:demo   # writes web/dist-demo
npm run screenshots  # retakes this page's four main screenshots, on a Mac with Xcode
```

Its data is in [`web/src/demo/`](web/src/demo), and [`web/demo/generate.py`](web/demo/generate.py) draws its models and pictures, with [`photo.py`](web/demo/photo.py) for the ones that stand in for photos. The live demo is hosted on Cloudflare, with the settings in [`web/wrangler.jsonc`](web/wrangler.jsonc).

[`PRINTSHOP.md`](PRINTSHOP.md) is the working manual: where data lives, how syncing behaves, and the rules for adding files to a project.

## License

[MIT](LICENSE). The filament color list, [`catalog.json`](app/printshop/catalog.json) and the demo's copy of it, comes from [Bambu Studio](https://github.com/bambulab/BambuStudio)'s source, so it isn't covered by this license.
