# Research: Bambu Lab A1 and AMS lite Support

Date: 2026-12-26. Bambu's wiki and store refuse automated reading, so apart from the owner's
pictures nothing here was read from an official page. Rows marked **Confirm** are checked by the
owner against Bambu before release.

## Facts

| Fact | Finding | Source | Confidence |
|---|---|---|---|
| Serial prefix | A1 `039`, A1 mini `030` | the list already in `models.py` | Community, **Confirm** |
| Status reports | Like the P1, only what changed after the first; ask for a full one rarely | [printlog-bridge](https://github.com/HoffmanEngineering/printlog-bridge/issues/85) | Good |
| AMS lite in reports | An AMS unit with `info`; last hex digit 2 or 5 is a lite (`AMS_MODELS`) | Bambu Studio; [ha-bambulab capture](https://github.com/greghesp/ha-bambulab/pull/2543), from an A2L | Good for the code, untried on an A1 |
| AMS lite readings | No humidity, temperature or drying | no sensor or heater in its specs | **Confirm** |
| Chamber | None: the printer is open | the owner's pictures | Confirmed |
| In the box | Purge wiper, spool holder, one PTFE tube, textured PEI plate, samples, 0.4 mm stainless hotend | Bambu's page, from the owner | Confirmed |
| Hotends | 0.2 stainless; 0.4, 0.6, 0.8 hardened; 0.4 stainless in the box | Bambu's page, from the owner | Confirmed |
| Plates and hotends | Textured, smooth, dual-texture PEI, SuperTack and Engineering plates; its own A1 hotends | Bambu's store, from the owner | Confirmed |
| Connecting | IP and access code under Settings, LAN Only Mode (page 3); serial under Settings, Device. Setup says to try with LAN Only off, and turn it on only if that fails, as no A1 has been tried | searches and wiki results, from the owner and the assistant | Accepted by the owner, not tried on an A1 |
| Z screws | Grease the two every 3 months | Bambu's A1 maintenance page, from the owner | Confirmed |
| X and Y rails | Clean and oil monthly. No grease | the same | Confirmed |
| Idler pulleys | Oil X and Y every 3 months; the head mustn't slide off the left | the same | Confirmed |
| Fans | Check part cooling and hotend fans weekly | the same | Confirmed |
| Hotend heater | Clean monthly | the same | Confirmed |
| By need or by the roll | Belts when the printer says; cutter every 3 rolls; extruder gear every 5; PTFE tube every 6 | the same | Confirmed |
| Slot positions | 1 and 2 left, 3 and 4 right; 2 and 3 are the lower pair | Bambu's AMS lite introduction, from the owner | Confirmed |
| AMS lite upkeep | Clean the filament hub and spool holders, tighten claws; new tubes every 2 months | Bambu's AMS lite maintenance page, from the owner | Confirmed |
| AMS lite spares | Rotary spool holder, feeder unit (replaced when worn) | the same | Confirmed |
| AMS lite box | 4 rotary spool holders | search results | **Confirm** |
| Other AMS | Any mix of up to 4 AMS, AMS 2 Pro and HT through the "AMS Hub - A1 Series" (firmware 01.07.00.00), never with a lite or an external spool | Bambu's A1 AMS connection guide, from the owner | Confirmed |
| Spares sold for the A1 | Kit, sock, wipes, sponge, oil, grease, glues, desiccants, PTFE tube, scraper, cutter, purge wiper, heatbed nozzle wiper | Bambu's store, from the owner | Confirmed |
| Wipers | A silicone nozzle wiper and a purge wiper, two different parts | the same | Confirmed |

## Decisions

### The AMS units a printer takes
- **Decision**: each model lists them (`ams` in `models.py` and `models.ts`), replacing the one
  shared `AMS_UNITS`.
- **Rationale**: FR-004, and no rule that reads "not this model".
- **Rejected**: a list on each AMS of the printers it fits (a second place to edit per model).

### A lite that doesn't say it's one
- **Decision**: if a unit sends no `info` and setup picked AMS lite for an A1, it is a lite.
  Its humidity and temperature are never shown.
- **Rationale**: otherwise it would be drawn and listed as a boxed AMS.

### Never a lite and another together
- **Decision**: picking or finding a lite takes other units off, and the other way round.

### AMS units on a change of model
- **Decision**: ones the new printer can't take go off with `was_on`, as plates and hotends do,
  and come back with that printer. `connected` is cleared.

### A1 mini
- **Decision**: stays unsupported. Its serial prefix is refused, "A1 mini" is never read as "A1"
  in part names, and order import treats it as its own printer.
- **Rationale**: both `printer_model` and the two-letter family match in order import would
  otherwise take it for an A1.

### Upkeep that depends on the AMS
- **Decision**: a job may name the AMS units it is for (`ams`). It shows when one of them is in
  use, or when none is listed. The desiccant job names the boxed units, so a lite alone hides it.
- **Rejected**: separate job lists per printer and AMS pair.

### What "Add accessory" offers
- **Decision**: each product in `bambu.ts` may name the models and AMS units it fits; none named
  means all. The printer offered is the owner's own model. The table is in
  [data-model.md](./data-model.md).
- **Rationale**: FR-016 in one table.

### Spares that differ by printer
- **Decision**: the server stamps `fits` on a new care part whose name differs by printer
  (silicone sock, wiping pad, purge wiper, filament cutter). Counting is unchanged.
- **Rationale**: FR-017. A later change can count them apart without guessing.

### The desk
- **Decision**: a new `AmsLite.svelte` in SVG, after [mockup-c.html](./mockup-c.html), sharing the
  slot labels and "Which spool?" card with `Ams.svelte`.
- **Rejected**: CSS boxes (the shapes are round and overlap).

### The Equipment scene
- **Decision**: an A1 carries no AMS on top. Every AMS stands beside it.

## Risks

- No A1: reports are made up from published descriptions.
- An A1 lite that reports differently from the A2L capture may need a fix from a real report.
- The lite on a phone: the spools get small. Look at it early.
