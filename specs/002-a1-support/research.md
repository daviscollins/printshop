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
| Plates | Textured, smooth, dual-texture PEI, SuperTack, 3D Effect | store listings via search | **Confirm**, above all Engineering plate (left out) |
| Other AMS | AMS, AMS 2 Pro, AMS HT through the A1 AMS hub, never with a lite | [A1 connection guide](https://wiki.bambulab.com/en/a1/manual/ams-connection-guide) via search | **Confirm** |
| Connecting | IP and access code on the LAN Only page of the screen's settings; serial under Device Information. LAN Only stays off | third-party guides via search | **Confirm** |
| Z screws | Grease the two every 3 months | [A1 maintenance](https://wiki.bambulab.com/en/a1/maintenance/basic-maintenance) via search | **Confirm** |
| X and Y rails | Oil only, monthly. No grease | the same | **Confirm** |
| AMS lite box and spares | Body, stand, 4 rotary spool holders; the holder and the feeder unit are replaced when worn | search results | **Confirm** |
| AMS hub | What Bambu calls it on an order | none | **Confirm** |
| Belts | Re-tension when the printer says so; no fixed interval | the same | **Confirm** |
| AMS lite upkeep | No fixed interval; clean dust, check rollers and tubes | [AMS lite maintenance](https://wiki.bambulab.com/en/ams-lite/maintenance/basic-maintenance) via search | **Confirm** |
| Slot positions | 1 and 2 left, 3 and 4 right | the owner's pictures | Which is front: **Confirm** |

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
