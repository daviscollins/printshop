# Ideas

Potential features. None of them is built or scheduled.

## Show that it runs on what you already do

One of printshop's real strengths is easy to miss: it hooks into things Bambu owners already do, rather than adding
steps. The hooks below are built. The idea is to make them the first thing a potential user reads, in the README and
beside the demo, ahead of the list of features. The first five follow a roll from its receipt to its last grams.

A draft:

> **Keep printing the way you do now.** Scan a spool, load the AMS, start a print, save a file. printshop picks it up
> from there, and the desk comes alive.

| What you already do | What printshop does with it |
| --- | --- |
| Order from Bambu, and get a receipt | Drop in a screenshot of it, the email or a PDF. After a quick check, the filament and accessories in it are on the way. |
| Scan a new spool in Bambu Handy | It appears on the shelf with its color, material and weight. If it was on order, it's marked as arrived. |
| Load it into the AMS | It shows in its slot on the desk. A sealed spool is marked open. |
| Print, from Bambu Studio, Handy or the printer | The print shows live on the desk. The spools it uses go down, it joins the history, and its hours count toward maintenance. |
| Use up a roll | Once the print is over, it asks if the roll is finished, then says how many more like it you have or have coming. |
| Save a file in your prints folder | It shows up in its project, in 3D if it's a `.3mf` or `.stl`. Every new folder is a project, and earlier saves are kept. |
| Print one of those files | The print is listed under the file, and a project that was only an idea moves to in progress. |
| Save a model to a MakerWorld collection named `Ideas` | It becomes a project, with its picture and link. |

What to be upfront about, so the promise holds:

- Setup comes first: connecting the printer and Bambu account, and choosing the folder.
- Adding the receipt is an extra step, because Bambu has no way for printshop to look orders up. It's a drop or a paste
  instead of typing in each roll. It's made for orders from Bambu's store.
- Filament on the way is marked as arrived by scanning or loading it. An AMS is too, once it's plugged in, but most other
  accessories take a click.
- Bambu's account is read every 15 minutes, so a scanned spool can take that long to appear. "Sync now" does it at once.
- Loading is recognized by Bambu's own tag. A spool without one may need to be picked for its slot by hand, and its
  weight only follows along if it's in Bambu's Filament Manager.
- Prints are matched to files by name. One that can't be matched is assigned by hand.

It's also a test for new features: can it work from something people already do, before asking them to do more?

## Retired nozzles and plates

When a nozzle or build plate reaches 100% of its maintenance hours and is retired, it isn't deleted. It gets a tiny chalk
outline or a velvet museum pedestal on the shelf, with its lifetime print hours engraved on a small brass plaque:
"Rest in Print: 1,420 hrs".

## Working with other open-source tools

From a comparison of printshop with other tools, added 2026-12-27. What it says about those tools hasn't been checked. The
idea behind it: printshop already has live printer data, 3D previews and the filament inventory in one container, so
connect to open standards and hardware rather than ask people to run a second server.

The tools it names:

- [Spoolman](https://github.com/Donkie/Spoolman): the usual open-source filament inventory. It doesn't talk to Bambu
  printers itself, but many tools, slicers and scales speak its REST API.
- [Bambuddy](https://bambuddy.cool/docs.html): a self-hosted command center for Bambu printers: print history, remote
  control, webhooks, partial filament deduction for failed prints.
- Manyfold: a self-hosted library for thousands of STL and 3MF files.
- OpenSpool: an open NFC tag standard and reader project for third-party spools.
- [FilaMan](https://www.filaman.app/index.html) and [SpoolmanScale](https://github.com/Niko11111/SpoolmanScale):
  3D-printable ESP32 scales with NFC readers that send a spool's weight over Wi-Fi.

### OpenSpool NFC tags

Identifying a third-party spool in your hand or in an AMS slot is manual today. Support the
[OpenSpool format](https://openspool.io/rfid.html) (`{"protocol": "openspool", "type": "PLA", "color_hex": "...",
"brand": "..."}`): write and read cheap NTAG215 stickers from the phone with Web NFC, and let OpenSpool readers assign
spools to AMS slots.

- Web NFC works only in Chrome on Android, so not on an iPhone.

### A Spoolman-compatible endpoint

Implement a small part of Spoolman's `/api/v1/spool` API, so scales like SpoolmanScale, label printers and slicer hooks
can point straight at printshop and update spool weights live, without running Spoolman too.

- Those devices can't use a passkey, so they would need their own way to sign in.

### Browse a Manyfold library

A drawer on the desk that lists an existing Manyfold library and opens a model in the 3D view, without storing it twice.

- The API path given (`GET /api/v1/manyfold/models`) was cited from Bambuddy's
  [wiki](https://wiki.bambuddy.cool/features/manyfold/), so check Manyfold's own API first.
- A Manyfold server at home would need a line in printshop's firewall (`net/rules.sh`).

### Filament used by failed prints

When a print fails or is canceled partway, count only what was used: up to the layer the printer stopped at, or else
total weight × progress. The idea is Bambuddy's approach, without running Bambuddy.

- printshop doesn't deduct sliced weights itself: spool weights come from what the printer and Bambu report. Check where
  those are actually wrong after a failed print before building this.
