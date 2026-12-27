<h1 align="center">
  <a href="https://printshop.daviscollins.com"><img src="docs/logo.svg" alt="printshop" width="420"></a>
</h1>

<p align="center"><b><a href="https://printshop.daviscollins.com">Try the live demo</a></b>, with made-up data. The 3D view needs a browser with WebGPU.<br>Setting up your own? Here's <a href="#what-you-need-to-set-it-up">what you need</a>.</p>

Self-hosted filament, project and print tracker for Bambu Lab printers. It shows what's on the shelf, what's in the printer, and every project with its versions and prints.

- **Filament.** Every spool and how much is left, kept up to date by the printer and Bambu's Filament Manager. Orders are imported from a screenshot, PDF or email.
- **Equipment.** Build plates, hotends and spares, plus maintenance that comes due by printing hours.
- **Projects.** A folder of `.3mf` and `.stl` files, grouped into parts and versions, with what changed between them. Every save is kept, and models open in 3D, layer by layer.
- **Sign-in.** Passkeys for the owner, and named links for guests, who can look but not change anything.

| | |
| --- | --- |
| <a href="docs/screenshots/filament.jpg"><img src="docs/screenshots/filament.jpg" alt="The desk, with the spools loaded in the AMS and the print that's running"></a> | <a href="docs/screenshots/equipment.jpg"><img src="docs/screenshots/equipment.jpg" alt="The printer and AMS units on a desk, with hours printed and maintenance"></a> |
| <a href="docs/screenshots/projects.jpg"><img src="docs/screenshots/projects.jpg" alt="Projects as drawers in a cart, each with a photo and its 3D model"></a> | <a href="docs/screenshots/project.jpg"><img src="docs/screenshots/project.jpg" alt="A project opened to its 3D view, with a layer slider and filament colors"></a> |

## What you need to set it up

**A computer that stays on**, on the same network as the printer, with [Docker](https://www.docker.com). On a Mac, also install [Caddy](https://caddyserver.com) with Homebrew, for the web addresses.

**A Bambu Lab P2S, X2D, P1S, A1 or A1 mini, with an AMS** (AMS 2 Pro, AMS or AMS HT, and on an A1 or A1 mini the AMS lite). printshop follows what's loaded through the AMS. **The X2D, the P1S, the A1 and A1 mini, and the AMS, AMS HT and AMS lite are in beta.** Support for more printers is coming.

**Help get them out of beta.** Only a P2S with an AMS 2 Pro has been tried on real hardware, so the rest needs people who own it. If that's you, try it and [open an issue](https://github.com/daviscollins/printshop/issues) saying what worked and what didn't: connecting (on an A1, whether LAN Only had to be on), the loaded spools and how much is left, a print from start to finish, and the maintenance list. Leave your access code and serial number out of it.

**From the printer**, to show what's loaded and what's printing:

You'll type these into the setup wizard when you first open printshop, not into a terminal.

- [ ] **IP address**, on the LAN Only page in a P2S's, X2D's, A1's or A1 mini's settings, or under WLAN on a P1S's screen. Reserve it in your router so it doesn't change.
- [ ] **Access code**, on the same page. Leave LAN Only off. If an A1 or A1 mini won't connect that way, turn LAN Only Mode on; that takes it off Bambu's cloud, so Bambu Handy can't watch it from away. Neither has been tried yet.
- [ ] **Serial number.** On a P2S, X2D, A1 or A1 mini, under Device Information and on the printer's label. On a P1S, on the QR code sticker inside the printer. Its first characters tell printshop which printer it is.

**From your Bambu account**, to bring in your filament library and past prints:

- [ ] **The account's email address**, and access to its inbox. Bambu emails a sign-in code, so there's no password to enter. Accounts that use an authenticator app aren't supported yet.

**Optional:**

- [ ] **A folder of projects**, with a folder in it for each one. It's `3D Prints` in iCloud Drive unless you set `PRINTS`, which is remembered.
- [ ] **A domain name** that points to the computer, with ports 80 and 443 reachable, to open it from anywhere with a passkey, and to invite guests. At home you don't need one.

Then run setup, and open printshop to connect the printer and your Bambu account:

```sh
git clone https://github.com/daviscollins/printshop.git
cd printshop
./setup.sh       # with a domain: PUBLIC_HOST=printshop.example.com ./setup.sh
```

On a Mac, open http://printshop.local. Browsers only allow WebGPU over https, so without a domain the 3D view works just on the computer itself. To have it on your other devices too, turn on https at home (on a Mac for now):

```sh
LOCAL_HTTPS=1 ./setup.sh
```

Then open http://printshop.local/https on each device, which shows how to trust printshop's certificate, once. That certificate can only vouch for `printshop.local`, not for any other website, and its key never leaves the computer.

Anywhere else, it's at http://localhost:8098 on that computer, and other devices need a reverse proxy you set up yourself. **If yours can be reached from the internet, it has to send the header `X-Printshop-Public: 1`** (and `PUBLIC_HOST` has to be set): printshop asks for a passkey only on requests that carry it or that arrive under that name, and treats all others as you, at home. To change the printer or Bambu details later, use Settings at the bottom of the page. Setup also asks whether to show what the filament for each print cost; that can be changed any time in Settings, at the bottom of the page.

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
| [`app/`](app) | The server: Python's standard library, plus `cryptography` to check passkeys. |
| [`tests/`](tests) | The server's tests. The page's tests are next to the code they test. |
| [`docker/`](docker), [`compose.yaml`](compose.yaml) | The server's container: read-only, without any privileges. |
| [`net/`](net) | Its firewall: on the local network it can reach only the printer's port. |

There's no database and no framework on the server. It's made for a single owner, and its data is a few JSON files that are easy to read, back up and fix by hand.

The server watches the printer over the local network (MQTT) and only ever reads from it. The page asks the server for its state every few seconds, and changes go to small JSON endpoints, all listed in `actions_for` in [`web.py`](app/printshop/web.py). What the server sends is described in [`types.ts`](web/src/types.ts).

A few places to start reading:

- [`app/printshop/spool_sync.py`](app/printshop/spool_sync.py) decides which spool is which when the printer, Bambu and the owner each know something different.
- [`app/printshop/orders.py`](app/printshop/orders.py) turns the text of an order, often misread from a screenshot, into spools and parts.
- [`web/src/App.svelte`](web/src/App.svelte) puts the page together.
- [`web/src/viewer/`](web/src/viewer) reads 3MF files in a worker and draws them.

## Working on it

The page needs Node 22.12 or later:

```sh
cd web
npm ci
npm run dev      # http://localhost:5173, with the data of the printshop at PRINTSHOP_API
npm run check    # types and formatting
npm test
npm run build    # writes app/dist, which the server serves right away
```

`main` is the latest release, tagged with its [semantic version](https://semver.org), and [Releases](https://github.com/daviscollins/printshop/releases) says what changed in each; work in progress is on `dev`.

To try a change to the server or the page without touching a running printshop, `./preview.sh` starts a second one at http://localhost:8097, with a copy of your data.

The server's tests run in its own image, so there's nothing to install:

```sh
docker compose build
docker run --rm -v "$PWD:/src:ro" -w /src printshop:local python -B -m unittest discover tests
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
