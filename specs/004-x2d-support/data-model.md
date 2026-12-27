# Data model: X2D

No migration: nothing saved is renamed or rewritten.

## Printer model (`models.py`, `models.ts`)

| Field | X2D | Note |
|---|---|---|
| id | `X2D` | added to `ModelId` |
| serial | `20P` | |
| offered / beta | true / true | offered only once every part below is in |
| nozzles (new, all models) | `("auxiliary", "main")` | names by reported id. Others: empty, one nozzle |
| readings | nozzle, bed, chamber, wifi | |
| report_every, partial | 0, false | as the P2S |
| ams | AMS 2 Pro, AMS, AMS HT | `amsOnTop` true |
| hotends | `P2S` | with the P2S's sizes, materials and high flow |
| bed | 256 | |
| family | `X2` | |
| stock | textured PEI plate; 0.4 hardened hotend, qty 3 | two fitted and the spare |
| spares | Silicone sock, Filament cutter (twice), Nozzle wiping pad, Unclogging pin, Flow blocker, Scraper, PTFE tube, Lubricant oil, Lubricant grease | |

## Upkeep jobs (days unless said; S = printshop's suggestion, said in the text)

| id | Job | Every | Required | `uses` | `ams` |
|---|---|---|---|---|---|
| xy | Oil the X and Y rods (never grease) | by hours a day, as P2S | yes | oil | |
| z | Grease the Z screws, oil the Z rods and bearings, then calibrate | by hours a day, as P2S | yes | grease | |
| camera | Clean the live view camera | 180 | yes | | |
| nozzles | Clean both nozzles and heater blocks | 30 S | | sock | |
| dust | Clean inside the chamber and its fans | 30 S | | | |
| extruder | Clean the main extruder | 90 S | | grease | |
| auxiliary | Clean the auxiliary extruder | 90 S | | grease | |
| plate | Wash the build plate | 10 prints S | | | |
| tip | Check wiper, socks and cutters | 30 S | | sock, wip, cutter | |
| filter | Check the carbon filter | 90 S | | filter | |
| tubes | Check the auxiliary and AMS tubes | 60 S | | ptfe, tube | |
| dry | Check AMS desiccant | 30 S | | desiccant | boxed |

## Parts

- `on_at` (new, hotends only): when it was last put on, in seconds. Missing counts as oldest.
- A printer with two nozzles keeps at most two hotend entries on; a third takes off the one with
  the oldest `on_at`. One entry alone with `qty` of 2 or more fills both.
- Both must be one `size`: putting on another size takes the others off. Bambu doesn't support
  mixed sizes yet (https://wiki.bambulab.com/en/x2d/manual/x2d-faq).
- On a change to a printer with fewer nozzles, the newest stay on and the rest are set aside
  with `was_on`.
- New product names: `Flow blocker` (care, X2D), `Filament Track Switch` (other).

## Kept from the printer (memory only)

`device.extruder`, `device.nozzle` and `aux`, merged as in [research.md](./research.md).
