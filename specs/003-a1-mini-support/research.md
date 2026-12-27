# Research: Bambu Lab A1 mini Support

Date: 2026-12-26. Planning adds to this.

## Upkeep, from Bambu's A1 mini maintenance page (given by the owner)

| Job | When | Note |
|---|---|---|
| Clean and oil the X rail | monthly | oil |
| Clean and oil the Z rail | monthly | oil, also the slider's filling hole; then move Z with the printer on |
| Clean and oil the Y rails | monthly | both sides |
| Grease the lead screw | 3 months | one screw, and its bottom bearing; grease preferred, oil allowed |
| Oil the X idler pulley | 3 months | X only |
| Clean the hotend's heater | monthly | |
| Part cooling and hotend fans | weekly | |
| Mainboard fan | when the printer says | a third fan |
| X and Y belts | when the printer says | no Z belt |
| Extruder and its gear | on trouble; gear every 5 rolls, 2 of carbon fiber | by rolls |
| Filament cutter | check every 3 rolls | by rolls |
| PTFE tube | every 6 rolls, 2 of abrasive, or when worn | by rolls |
| Nozzle wiper | when damaged | two parts: a silicone wiper on its base, and a metal plate |
| Purge wiper | on buildup or deformation | |
| Build plate | regularly | textured PEI |

Printer off and unplugged for maintenance, except where the page says to move an axis.

## Differences from the A1

- A Z rail to oil, and one lead screw instead of two.
- Only the X idler is oiled.
- A mainboard fan.
- Its nozzle wiper is its own part, with a metal plate.

## In the box, from Bambu's packing list (given by the owner)

Both versions: purge wiper, spool holder, textured PEI plate (both sides usable), sample
filament, unclogging pin, Allen keys, cable organizer, scraper blade, lubricant oil and grease.

- Non-combo: one 520 mm PTFE tube.
- Combo: AMS lite (body, stand, 4 rotary spool holders) and PTFE tubes, 2 of 580 mm and 2 of
  700 mm.

For the starter kit: purge wiper, PTFE tube, unclogging pin, lubricant oil, lubricant grease and
scraper, with the plate and hotend. The list doesn't name the installed hotend: **Confirm** it is
0.4 mm stainless steel.

This also confirms the AMS lite's box for the A1. The A1's own starter kit has only the purge
wiper and PTFE tube, from a store picture of the main items: **Confirm** against its packing
list, which likely names the pin, oil, grease and scraper too.

## The A1's box, from Bambu's packing list (given by the owner)

Both versions: purge wiper, spool holder, one 600 mm PTFE tube, textured PEI plate, sample
filament, unclogging pin, Allen keys, heatbed nozzle wiper, cable organizer, scraper blade,
lubricant grease and oil, footpad. The combo adds the AMS lite with 4 rotary spool holders, its
top mount screws, PTFE tubes (2 of 730 mm, 2 of 830 mm) and a spare filament cutter.

Two faults in 1.2.0:

- The A1 starter kit has only the purge wiper and PTFE tube. It lacks the unclogging pin, nozzle
  wiping pad, scraper, lubricant oil and grease, and the combo's spare cutter.
- The AMS lite tube job gives 580 and 700 mm. An A1 combo's are 730 and 830 mm, so the job
  shouldn't give lengths.

The packing list says grease for the Y rail; the newer maintenance page says oil, which the app
follows.

## Build plates, from Bambu's store (given by the owner)

For the A1 mini: textured PEI, smooth PEI, dual-texture PEI and 3D Effect. The owner found no
SuperTack or Engineering plate, so neither is offered for the mini.

## Other facts

| Fact | Finding | Source | Confidence |
|---|---|---|---|
| Serial prefix | `030` | the list in `models.py` | Community, **Confirm** |
| Reports, readings | As the A1: only changes after the first; nozzle, bed, Wi-Fi | same family | **Confirm** |
| Connecting | As the A1; setup says to try with LAN Only off | A1 research | **Confirm** |
| AMS | AMS lite, or boxed units through the A1 AMS Hub, never both | Bambu's A1 connection guide | Confirmed |
| Hotends | The A1's; 0.4 mm stainless installed | maintenance page, store | Installed one: **Confirm** |
| Spares sold | Sock, cutter, PTFE, oil, grease, glues, sponge, wipes, scraper, purge wiper (A1 series), the mini's own nozzle wiper | Bambu's store, A1 series | Confirmed |

## Decisions

### The model's name and id
- **Decision**: `A1 mini`, used as is in names and notes.
- **Rationale**: every model's id is its printed name.
- **Consequence**: nothing may find a model by looking for its id inside a name, since "A1" is
  inside "A1 mini". One helper on each side tells which printer a name means.

### Hotends shared with the A1
- **Decision**: each model names its hotend group (`hotends`); the mini's is `A1`. A hotend's
  `fits` holds the group, so nothing saved changes, and A1 hotends stay on across A1 and mini.
- **Rejected**: a list of models on each hotend (a second format to read).

### Plates of another size
- **Decision**: a plate records `bed` when it isn't 256 mm (`"180"`). Missing means 256. It is
  part of what makes two plates the same product, and a plate of the wrong size stays off.
- **Rationale**: FR-008 with no migration, and 256 mm printers go on sharing plates.
- **Rejected**: reusing `fits` (a P2S plate would no longer fit an A1); different product names
  (an order line wouldn't match them).
- The plate's card says "180 mm", so two "Textured PEI plate" entries can be told apart.

### Order import
- **Decision**: each model has a `family` (`P2`, `P1`, `A1`, `AM` for the mini). A line for the
  "A1 series" is for both.

### The A1's starter kit (FR-012)
- **Decision**: fix what is added from now on. The button isn't brought back for boards already
  filled: **the planner's default, not the owner's answer**.
- The spare cutter is added only when an AMS lite is listed.

### The AMS lite tube job (FR-013)
- **Decision**: no lengths in the text.

## Still wanted

Nothing that blocks the work.
