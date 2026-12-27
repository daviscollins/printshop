# Research: X2D

No X2D has been seen. "Studio" is Bambu Studio's source, "ha" is greghesp/ha-bambulab, whose
`tests/pybambu/X2D.json` holds captured X2D reports.

## Which reported nozzle is which

- **Decision**: extruder and nozzle id **1 is main**, **0 is auxiliary**.
- **Why**: Studio's X2D definition ([N6.json](https://github.com/bambulab/BambuStudio/blob/master/resources/printers/N6.json))
  names id 0 "Auxiliary" and id 1 "Main". This is the reverse of the H2D.
- **Rejected**: id 0 as main, which ha and Studio's older comments assume for the H2D.
- **Confidence**: good, but read from Studio's files, not seen on a printer.

## Nozzle readings

- `device.nozzle.info[]`: `id`, `diameter` (number or string), `type` such as `HS01`, whose
  third and fourth characters are the material: `00` stainless, `01` hardened steel, `05`
  tungsten carbide. `device.nozzle.exist` has a bit for each id fitted.
- `device.extruder.info[]`: `id`, `temp`, an integer with the current temperature in its low 16
  bits and the target above.
- **Decision**: an X2D's nozzles come from these only. The top-level `nozzle_temper`,
  `nozzle_diameter` and `nozzle_type` are still sent, but in one capture they matched neither
  nozzle. Source: Studio's `DevNozzleSystem.cpp`, `DevExtruderSystem.cpp`; ha's captures.

## Which nozzle an AMS feeds

- The unit's `info` is a hex string. Bits 0-3 are the AMS type (read already), bits 8-11 the
  extruder id.
- Id `0xE` is no nozzle of its own. With a Filament Track Switch it means both. The switch is
  said to be installed by bit 29 of the report's top-level `aux` hex string, not by the
  `fila_switch` block. Source: Studio's `DevFilaSystem.cpp`, `DevFilaSwitch.cpp`.
- **Decision**: 0 auxiliary, 1 main, 0xE with the switch both, anything else unnamed.

## Full and changed-only reports

- Every X2D capture found is a full one. Whether it later sends only changes is unknown.
- **Decision**: treat it as the P2S (no request limit, not `partial`), and merge `device` one
  level deep, so a report holding only `device.extruder` keeps `device.nozzle`.
- **Rejected**: the P1S rules, which would keep an emptied slot looking full on a printer that
  does send everything.

## Telling the model

- Serial numbers start `20P` (community projects, one confirmed unit).

## Connection details on the screen

- Bambu's screen page refused to be read. The wizard uses the P2S's wording. Unverified.

## Fit and upkeep

See [bambu-notes.md](./bambu-notes.md). Hotends are sold as "H2/P2S/X2D", so the X2D joins the
P2S's hotend group and materials.

## Plates on a change of printer

The spec said plates stay in use between P2S and X2D. printshop takes the plate off on every
change of model and adds the new one's stock plate, which for these two is the same textured
plate. **Decision**: leave that as it is, so other printers don't change, and word the spec so.
