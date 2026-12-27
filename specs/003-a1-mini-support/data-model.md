# Data model: A1 mini

No migration: nothing saved is renamed or rewritten.

## Printer model (`models.py`, `models.ts`)

| Field | A1 mini | Note |
|---|---|---|
| id | `A1 mini` | added to `ModelId` |
| serial | `030` | leaves `UNSUPPORTED` |
| offered / beta | true / true | |
| readings, report_every, partial | as A1 | |
| ams | AMS lite, AMS 2 Pro, AMS, AMS HT | |
| amsOnTop | false | |
| hotends (new, all models) | `A1` | others: their own id. The group a hotend's `fits` holds |
| bed (new, all models) | 180 | others 256 |
| family (new, server) | `AM` | P2 `P2`, P1S `P1`, A1 `A1` |
| stock | textured PEI plate (bed 180), 0.4 stainless hotend | |
| spares | Purge wiper, PTFE tube, Unclogging pin, Lubricant oil, Lubricant grease, Scraper | |
| lite_spares (new) | none | A1: Filament cutter |

A1 `spares` becomes: Purge wiper, PTFE tube, Unclogging pin, Nozzle wiping pad, Scraper,
Lubricant oil, Lubricant grease; plus Filament cutter when an AMS lite is listed.

## Upkeep jobs (days unless said; S = printshop's suggestion, said in the text)

| id | Job | Every | Required | `uses` | `ams` |
|---|---|---|---|---|---|
| x | Clean and oil the X rail | 30 | yes | oil | |
| zrail | Clean and oil the Z rail | 30 | yes | oil | |
| y | Clean and oil the Y rails | 30 | yes | oil | |
| z | Grease the lead screw and its bottom bearing | 90 | yes | grease, oil | |
| idlers | Oil the X idler pulley | 90 | yes | oil | |
| heater | Clean the hotend's heater | 30 | yes | sock | |
| fans | Check the cooling fans (mainboard's when the printer says) | 7 | yes | | |
| plate | Wash the build plate | 10 prints S | | | |
| tip | Check sock, wipers and cutter | 30 S | | sock, wip, cutter | |
| tubes | Check the PTFE tubes | 60 S | | ptfe, tube | boxed |
| litetubes | Replace the AMS lite's tubes (no lengths) | 60 | yes | ptfe, tube | AMS lite |
| belts | Check X and Y belt tension, or when the printer asks | 180 S | | | |
| dry | Check AMS desiccant | 30 S | | desiccant | boxed |
| lite | Clean the AMS lite | 90 S | | | AMS lite |

## Parts

- `bed` (new): on plates only, `"180"` or missing (256).
- `fits`: nozzles hold the hotend group; spares that differ hold the model, as now.

## What "Add accessory" offers the mini

Its hotends; textured, smooth, dual-texture and 3D Effect plates (180 mm); the printer; its AMS
units; the A1's spares list. Not SuperTack, Engineering or an air filter.

## Rules

- On a change of model, hotends stay on when both models share a group. Plates come off as now.
- A plate whose size isn't the printer's can't be on it.
- Printer hours never count another model's account prints.
