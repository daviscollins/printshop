# What a model must describe

A model is added by giving both entries, and nothing else (FR-017). No code treats "not this
model" as another one (FR-018).

## app/printshop/models.py

| Field | P2S | P1S |
|---|---|---|
| id, serial prefix | P2S, `22E` | P1S, `01P` |
| offered in the wizard | yes | once its upkeep is in |
| known unsupported prefixes | shared list, e.g. `01S`, `00M`, `039`, `030`, `094` | |
| upkeep jobs and axis intervals | today's list | P1S list: no oil on the X rods |
| box contents | today's kit | textured plate, 0.4 stainless hotend, spares |
| readings | nozzle, bed, chamber, wifi | nozzle, bed, wifi |
| seconds between full-report requests | 0 | 300 |

The serial prefixes of unsupported models are community data.

## web/src/lib/models.ts

name; printer drawing; where to find IP, serial and access code; hotend sizes, materials and
flows; hardware offered in "Add accessory"; the box name used in wording.

P1S values are filled in only after the **Confirm** rows in research.md are checked.
