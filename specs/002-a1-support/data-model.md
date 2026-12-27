# Data model: A1 and AMS lite

Nothing existing is renamed or rewritten; there is no migration.

## Printer model (`models.py`, `models.ts`)

| Field | A1 | Note |
|---|---|---|
| id | `A1` | added to `ModelId` |
| serial | `039` | leaves `UNSUPPORTED`; `030` stays |
| readings | nozzle, bed, wifi | |
| report_every / partial | 300 / true | as the P1S |
| stock | textured PEI plate, 0.4 stainless hotend | |
| spares | Purge wiper, PTFE tube | starter kit; the spool holder and samples are not tracked |
| ams (new, all models) | AMS lite, AMS 2 Pro, AMS, AMS HT | P2S and P1S: AMS 2 Pro, AMS, AMS HT |
| hotends (page) | 0.2 stainless; 0.4 stainless, hardened; 0.6, 0.8 hardened | standard flow only |
| amsOnTop (page, new) | false | true for P2S and P1S |
| beta (page, new) | true | P1S too; P2S false. Every AMS but the 2 Pro is tagged the same way |
| amsNote (page, new) | the hub note | none for P2S and P1S |

## What "Add accessory" offers

| Product | Offered when |
|---|---|
| Hotends | the model's own list (`Model.hotends`) |
| Textured, smooth, dual-texture PEI, SuperTack, Engineering, 3D Effect plates | always |
| The printer | only the owner's model |
| AMS units | the ones in `Model.ams` |
| Nozzle wiping pad, silicone sock, filament cutter, unclogging pin, PTFE tube, lubricant oil and grease, glue stick, liquid glue, scraper | always |
| Air filter | P2S, P1S |
| Purge wiper (new) | A1 |
| Nozzle cleaning sponge, cleaning wipes | A1 |
| Desiccant, silicone desiccant, molecular sieve desiccant | a boxed AMS is in use, or none is listed |
| AMS lite rotary spool holder, AMS lite feeder unit (new, **Confirm**) | an AMS lite is in use |

Spares that differ by printer, which get `parts.fits`: silicone sock, filament cutter, nozzle
wiping pad, purge wiper.

"Purge wiper" is its own product, here and in order import. It is no longer read as "Nozzle
wiping pad".

## Upkeep job

Adds optional `ams`: the units it is for. A1 jobs (days unless said; **S** = printshop's
suggestion, said in the job's text):

| id | Job | Every | Required | Spares (`uses`) | ams |
|---|---|---|---|---|---|
| x | Clean and oil the X rail, never grease | 30 | yes | oil | |
| y | Clean and oil the Y rails | 30 | yes | oil | |
| z | Grease the Z screws | 90 | yes | grease | |
| idlers | Oil the X and Y idler pulleys | 90 | yes | oil | |
| heater | Clean the hotend's heater | 30 | yes | sock | |
| fans | Check the cooling fans | 7 | yes | | |
| plate | Wash the build plate | 10 prints S | | | |
| tip | Check sock, wipers and cutter | 30 S | | sock, wip, cutter | |
| tubes | Check the PTFE tubes | 60 S | | ptfe, tube | AMS 2 Pro, AMS, AMS HT |
| litetubes | Replace the AMS lite's tubes | 60 | yes | ptfe, tube | AMS lite |
| belts | Check belt tension, or when the printer asks | 180 S | | | |
| dry | Check AMS desiccant | 30 S | | desiccant | AMS 2 Pro, AMS, AMS HT |
| lite | Clean the AMS lite, check its rollers | 90 S | | | AMS lite |

P2S and P1S `dry` also name the boxed units, which changes nothing they see.

## Parts (`data/library.json`)

- `was_on`: now also on AMS gear the new printer can't take.
- `fits`: now also on care parts that differ by printer. Missing means unknown, not P2S.
- `connected`: cleared on a change of model.

## AMS unit (what the page is sent)

`model` may be `AMS lite`: four slots, `humidity` and `temp` null, `drying` 0.

## Rules

- At most one kind of "lite or boxed" is `on` at a time.
- `ams` in `printer.json` must be one the model takes; one that isn't is dropped, not saved.
