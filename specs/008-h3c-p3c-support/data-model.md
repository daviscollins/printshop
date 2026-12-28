# Data model: H3C and P3C

No migration. Nothing saved is renamed, and other printers' data isn't rewritten.

## Printer model (`models.py`, `models.ts`)

Two new fields on every model, checked equal on both sides:

| Field | Meaning | H3C | P3C | Others |
|---|---|---|---|---|
| tools | positions in the rack | 9 | 7 | 0 |
| own_ams | the AMS that is part of it | `AMS 3H` | `AMS 3P` | "" |

The rest:

| Field | H3C | P3C |
|---|---|---|
| serial | `32X` | `331` |
| offered / beta | true / true, once every part is in | the same |
| nozzles | empty: the tools say it | the same |
| readings | nozzle, bed, chamber, wifi | the same |
| report_every, partial | 0, false | the same |
| ams (external, optional) | AMS 2 Pro, AMS, AMS HT | the same |
| hotends | `H3C` | `H3C` |
| bed | 330 | 256 |
| family | `H3C` | `P3C` |
| stock, on the printer | textured PEI plate; 9 tools, 0.4 hardened steel, the one at position 8 for 2.85 mm | textured PEI plate; 5 tools, 0.4 hardened steel |
| spares | Unclogging pin, Nozzle wiping pad, Flow blocker, Scraper, Lubricant oil, Lubricant grease, Grease for Toolhead, FEP tube (3), Desiccant (4) | the same |

`AMS_MODELS` gains 6 `AMS 3H` and 7 `AMS 3P`. Neither is ever offered as an accessory or in setup.

## Tool (a part of the new kind `tool`)

| Field | Note |
|---|---|
| id, name, note, place, link, price, state | as every part; name is "PrintTool" unless the owner changes it |
| fits | `H3C` or `P3C`: a tool fits only its own printer |
| on, position | on the printer, and where: 1 to the model's `tools`. No position when off |
| size, material | the nozzle's, from the report when there is one |
| for_thick | made for 2.85 mm filament |
| hours | the last reported. Kept when the tool comes off only if it has an `sn`; missing if never reported |
| sn | from the printer, to follow the tool. Never sent to the page or logged |
| was_on | as other parts, on a change of printer |

Rules:

- `qty` is always 1, and identical tools are never merged.
- Two tools can't have one position. Putting one on asks which slot it goes in, and says what comes
  off if that one is taken. Without an answer (several added at once) it's the lowest free one.
- Any mix of sizes is allowed.
- A position reported as empty takes its tool off and keeps the item. A report that leaves a position
  out changes nothing.
- A report without `sn` ("" or `N/A`) matches by position only.
- Matching order is in [research.md](./research.md#following-a-tool-from-report-to-equipment).
- On a change of printer all go off with `was_on`, and come back to their positions.
- A tool deleted by hand comes back only when the printer next reports a change to its position, as
  with AMS units.

Spare hotends stay kind `nozzle`, `fits` `H3C`, and are never `on` for these printers.

## Built-in AMS

Not a part. It comes from the model, is drawn with the printer, and is left out of what
`Accessories.connected` adds. Its slots are `32-0`…`32-8` or `33-0`…`33-6`, using the unit number
the printer reports.

## Upkeep jobs

New in a job's description: `hours` (printed), `codes` (warnings that make it due), and `needs`
(`"dryer"`). A job with `codes` and no interval has no date. S = printshop's suggestion, said in the
text. Both printers unless said.

| id | Job | Every | Required | Codes | `uses` |
|---|---|---|---|---|---|
| axes | Oil the X rails, Y and Z rods (never grease X or Y) | when asked | yes | 0004 | oil |
| z | Grease the Z screws, then calibrate | when asked | yes | 0002 | lubricant grease |
| belts | Tension the X and Y belts, then calibrate | when asked | yes | belts | |
| filter | Replace the air filter | 1440 hours | yes | filter | filter |
| rack | Oil the rack's bearings and rods | 90 days S | | 0005 | oil |
| lock | Grease the toolhead's cam and locking pin | 90 days S | | 0005 | toolhead grease |
| tools | Wipe the tools' hotends | 30 days S | | | |
| wheel | Clean the extruder wheel | 90 days S | | | |
| cameras | Wipe the cameras | 90 days S | | | |
| dust | Clean inside the chamber and its fans | 30 days S | | | |
| plate | Wash the build plate | 10 prints S | | | |
| tubes | Check the tools' and AMS's tubes | 60 days S | | | fep, ptfe, tube |
| dry | Check the AMS's desiccant | 30 days S | | | desiccant |
| inlets | Clean the AMS's inlets, grease their gears (H3C) | 180 days S | | | lubricant grease |
| dryer | Dust the dryer's fan (needs `dryer`), and lubricate the air flap's gears (H3C) | 90 days S | | | |

- Codes are written in full in [research.md](./research.md#upkeep-the-printer-asks-for).
- The belts text has the P3C's "every 2 months if you fitted the Z tensioner screws".
- Idler pulleys (on noise) and cold pulls (before TPU) go by what the owner hears or prints, so they
  are lines in the axes and tools texts, not jobs.
- "Grease for Toolhead" and "Lubricant grease" never stand in for each other.
- `dryer` in `care.json` remembers whether one was last reported, so the job doesn't come and go when
  the printer is off.

## Orders

New names: `PrintTool` (tool), `Grease for Toolhead` and `FEP tube` (care), `AMS 3P filament dryer`,
`External AMS buffer`, `Ceramic bypass feed`, `BirdsEye camera`, `DrawTool` and `CutTool` (other).
`P3C` joins the printer names, and "H3C/P3C" fits both.

## Kept from the printer (memory only)

`device.nozzle` merged by `addr_id`, `device.extruder`, `vir_slot` merged by `id`, and `zone_info`.
