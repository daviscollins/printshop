# Ideas

Potential features. None of them is built or scheduled.

## Retired nozzles and plates

When a nozzle or build plate reaches 100% of its maintenance hours and is retired, it isn't deleted. It gets a tiny chalk
outline or a velvet museum pedestal on the shelf, with its lifetime print hours engraved on a small brass plaque:
"Rest in Print: 1,420 hrs".

## Filament Chicken

The signs on the spool are built, as a wobble and a golden light (`specs/006-filament-usage/`). The badge isn't.

- A spool with less than about 30 g left gets a subtle nervous sweat drop, or a faint trembling aura, on its shelf icon.
- Starting a print that needs more filament than the spool has left stamps a tiny "GODSPEED" or "FILAMENT CHICKEN" badge
  on the active job card.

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
