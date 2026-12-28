# H3C and P3C: notes from research

Gathered 2026-12-27. "ha" is greghesp/ha-bambulab. Nothing here was seen on a real printer by us.
Confirm against a real report before relying on it.

## Hardware

From third-party articles on Bambu's launch pages: 3DBite
([H3C](https://3dbite.com/bambu-lab-h3c-launched-confirmed-specs-vs-rumours/),
[P3C](https://3dbite.com/bambu-lab-p3c-launched-full-specs-uk-price/)),
[Notebookcheck](https://www.notebookcheck.net/150-hours-with-the-Bambu-Lab-H3C-Is-it-worth-upgrading-to-the-nine-toolhead-flagship.1475721.0.html),
[SimplyPrint](https://simplyprint.io/compatibility/bambu-lab-h3c),
[3D Printing Industry](https://3dprintingindustry.com/news/bambu-lab-p3c-technical-specifications-and-pricing-257229/).

| | H3C | P3C |
| --- | --- | --- |
| Launched | 2026-11-03 | 2026-11-24 |
| Print volume, mm | 330 × 320 × 325 | 256 × 256 × 260 |
| Tools in the box | 9: eight 1.75 mm, one 2.85 mm (in slot 8) | 5, all 1.75 mm; 2.85 mm optional |
| Nozzles | 0.4 mm hardened steel in the box; 0.2, 0.6, 0.8 sold | the same |
| Nozzle / bed limit | 350 / 120 °C | 300 / 110 °C |
| Its AMS | AMS 3H: the printer's top cover, reads tags, feeds by itself | AMS 3P: on top, reads tags, filament pushed in by hand |
| Slots, from the front | 1 3 5 7 9, with 2 4 6 8 behind and between them | 1 3 5 7, with 2 4 6 behind and between them |
| Drying | Slots 6 and 8, up to 85 °C | Optional module, slots 2 and 4, up to 75 °C |
| No bypass port on | Slots 2 and 4 | Slots 2 and 6 |
| Colors at most | 24 | 22 |

- External units: AMS, AMS 2 Pro, AMS HT, up to four, through an optional buffer on tool 1. The
  P3C needs firmware 01.01.00.00 for them. From a search summary of Bambu's
  [H3C guide](https://wiki.bambulab.com/en/h3c/manual/ams-connection-guide) and others.
- Where each slot stands is from search summaries of
  [Tom's Hardware](https://www.tomshardware.com/3d-printing/bambu-lab-h3c-3d-printer-review) and
  [ha-bambulab issue 2257](https://github.com/greghesp/ha-bambulab/issues/2257) for the H3C, and of Bambu's
  [AMS 3P page](https://wiki.bambulab.com/en/ams3p/manual/component-introduction) for the P3C.
- Sources disagree on the P3C's Multi-Material Combo: six or seven tools.

## How they look

From the owner's front-on pictures, 2026-12-27, which aren't in the repository. Proportions are read
off by eye, as shares of the whole height with the AMS on.

Both are one tall tower: a printer with its AMS standing on it, slightly narrower at the top.

| | H3C | P3C |
| --- | --- | --- |
| Width to height | about 0.49 | about 0.44 |
| AMS on top / printer below | about 41 / 59% | about 44 / 56% |
| Body | Light silver grey | Mid grey, darker than the H3C |
| Spools seen through the lid | Five in front, the rest in a row behind | None loaded in the picture; seven orange-tipped tubes |
| Tool docks behind the door | 9, all lit | 7, the first five lit and two dark |

The same on both:

- AMS: a clear rounded lid across the top with a handle at its lower edge, then a dark smoked
  panel with the tubes fanning down behind it.
- Printer: a frame around one tall dark glass door, hinged on the left with a handle on the right.
- Screen: landscape, at the top left, standing up over the seam between printer and AMS.
- Inside: a row of docks with a small white light each, the tools hanging under them, and the bed
  across the lower half.
- Lettering at the right of the AMS and of the printer. Left off our drawings.

## Maintenance

In our own words, from 13 of Bambu's pages the owner saved on 2026-12-27, all edited 2026-12-07
but the packing lists (2026-12-25). The pages themselves aren't kept here. Main ones:
[H3C](https://wiki.bambulab.com/en/h3c/maintenance/periodic-maintenance), [P3C](https://wiki.bambulab.com/en/p3c/maintenance/periodic-maintenance).

| Job | H3C | P3C | How often Bambu says |
| --- | --- | --- | --- |
| Clean and lubricate X, Y and Z | yes | yes | When the printer says: it checks the axes itself |
| Replace the air filter | yes | yes | 1440 hours of printing |
| Tension the X and Y belts | page not saved | yes | When the printer says, from a scan before printing |
| Grease the toolhead's cam and locking pin | yes | yes | "regular" |
| Clean the extruder wheel | yes | yes | After prolonged use, or when debris shows |
| Wipe the hotends | yes | yes | none given |
| Oil the tool rack's bearings, both ends | yes | yes | none given |
| Wipe the cameras | live view, toolhead, BirdsEye | live view, BirdsEye if fitted | "regularly" |
| Dust the fans | part, hotend, chamber | part, hotend, the one behind the filter | "regularly" |
| Straighten or replace the tools' filament tubes | yes | yes | When deformed, by a hot chamber |
| Oil the 12 idler pulleys | yes | yes | On unusual noise |
| Cold pull | yes | yes | Before TPU in a nozzle that printed something else; on repeated extruder motor errors |
| AMS: desiccant | in the box and the dryer's lid | both sides, and the optional dry box cover | "regularly" |
| AMS: tubes | yes | yes | "regularly", when worn |
| AMS: clean the inlets, grease their gears | yes, 5 sets of gears | not on the page | "regularly" |
| AMS: dust the dryer's fan | yes | only with the optional dryer | "regularly" |
| AMS: lubricate the air flap's gears | yes | not on the page | "regular" |

- Only the filter has a number, apart from the P3C's belts in one case (see its box). Every other interval would be printshop's own and says so.
- Three lubricants, not to be mixed up: oil for the X and Y rails, Z rods, pulleys and rack
  bearings, never grease on X and Y; grease for the three Z screws; Grease for Toolhead for the
  cam and locking pin.
- The axis details are from the H3C's page. The P3C links to its own, which wasn't saved.
- After Z or belt work, run the printer's Vibration Compensation calibration.
- A P3C's Z belt tensions itself, unless the owner has fitted the slider screw from the toolbox.
- None of the pages mentions washing the build plate.

## In the box

H3C, from its [packing list](https://wiki.bambulab.com/en/h3c/manual/acc-in-the-box). Bambu says it may change.

- On the printer: textured PEI plate. The AMS 3H is in a second box, with desiccant.
- Worth keeping track of: unclogging pin, nozzle wiping pad, flow blocker pad, scraper blade,
  lubricant oil, lubricant grease, Grease for Toolhead, FEP tubes (3), desiccant (4).
- Tools: H1.5 and H2.0 Allen keys, magnet, toolhead motor release socket.
- To put together: touchscreen, power cords for the printer and the AMS's dryer, 6-pin cable,
  tube connector for a printed spool holder, screws.
- The list doesn't mention the nine tools, a spare hotend or a spare cutter.

P3C, from its [packing list](https://wiki.bambulab.com/en/p3c/manual/acc-in-the-box), also edited 2026-12-25. The
same as the H3C's, tools and lubricants included, except:

- Its AMS is the AMS 3P, with desiccant (4). No dryer power cord, as the dryer is optional.
- No connector for a printed spool holder.
- Also in the toolbox: screws for the Z belt's tensioner, to be fitted if the bed makes a noise at
  its lowest. The Z belt then no longer tensions itself, and Bambu says to check the belts every 2
  months. printshop can't tell whether they're fitted.
- The list doesn't mention the five tools, a spare hotend or a spare cutter either.

## Parts and accessories

From the owner's screenshots of Bambu's US store on 2026-12-27: all 38 items for the P3C and all 36 for
the H3C.

- **Sold as "H3C/P3C"**, so they fit both: Hotend, High Flow Hotend, Hotend for 2.85mm Filament,
  Buffer for External AMS, and the craft tools below. The Ceramic Bypass Feed is for the "AMS 3H/3P".
- **Sold for each on its own**, one named for the H3C and one for the P3C: 0.4mm PrintTool, 0.4mm
  PrintTool (for 2.85mm filament), BirdsEye Camera.
- **Only for the P3C**: Filament Dryer - AMS 3P. **Only listed for the H3C**: Vision Encoder.
- A PrintTool and its hotend are separate things: the hotend is also sold alone and goes in the tool.
  The hotends fit both printers, while a PrintTool is for one or the other.
- **H3C plates**: Textured PEI, Engineering, Cool Plate SuperTack. No Dual-Texture or 3D Effect. The H2
  Series page lists the same three, so they may share a size. The listing doesn't show it.
- **P3C plates**: Textured PEI, Dual-Texture PEI, Engineering, Cool Plate SuperTack, 3D Effect. The same
  five are listed for the X2D, which takes the P2S's 256 mm ones. That suggests the P3C does too, but
  the listing doesn't show the size.
- **Craft tools**: DrawTool Kit, CutTool with Fine-Point Blade, Crafting Upgrade Kit, markers and
  refills, foil transfer and deboss tips, Crafting Platform, LightGrip and StrongGrip cutting mats.
  The DrawTool and CutTool are built like a PrintTool, cable included, so one probably takes a place in
  the rack. How the printer reports that isn't known.
- The rest are general tools (cutters, tweezers, files, screwdrivers, soldering), not particular to
  either printer.
- The BirdsEye camera is sold apart for both, so an H3C may not have one either, though its
  maintenance page doesn't call it optional.
- The nozzle sizes and materials of the hotends aren't visible in the listing.

## What they report

From ha's [sample reports](https://github.com/greghesp/ha-bambulab/tree/main/custom_components/bambu_lab/pybambu/mock_data),
tests and issues. Its P3C sample is made up from an H3C's: it says unit 36, while a real P3C says
33 ([2422](https://github.com/greghesp/ha-bambulab/issues/2422)).

- **The built-in AMS** is one unit in `ams.ams`: id 32 with 9 trays (H3C), id 33 with 7 (P3C). The
  last hex digit of `info` is 6 for the AMS 3H and 7 for the AMS 3P. Trays have the usual fields,
  `remain`, `remain_g` and `tray_uuid` included.
- **Flat slot numbers**: 28-36 (AMS 3H) and 37-43 (AMS 3P).
- **Occupancy**: `tray_exist_bits` has them at the flat number too (`30000000` is bits 28 and 29).
- **Humidity** is per zone in `zone_info` (`zone_slots`, `humidity_raw`, `temp`, `dry_time`), not on
  the unit ([2209](https://github.com/greghesp/ha-bambulab/issues/2209)).
- **What's printing**: one entry in `device.extruder.info`. Its `snow` is unit × 256 + tray: 8192 is
  unit 32, tray 0.
- **Tools**: `device.nozzle.info`, ids from 16 up (16 is tool 1), with `diameter`, `type`, `temp`,
  `snow`, `sn`, `wear`, and `p_t`, which looks like seconds printed. `exist` is a bit field by id.
- **Temperature**: the single `nozzle_temper` often follows a parked tool, for up to 5 minutes
  ([2490](https://github.com/greghesp/ha-bambulab/issues/2490)). Use the mounted tool's own.
- **Fed past the AMS**: `vir_slot` ids run 247-255 on an H3C (slot 8 is 248) and 249-255 on a P3C.
  With 2.85 mm TPU the AMS tray reads empty
  ([2535](https://github.com/greghesp/ha-bambulab/issues/2535)).
- **A removed spool** can still read as loaded on a P3C
  ([2487](https://github.com/greghesp/ha-bambulab/issues/2487)).
- **External input on tool 1** can look like slot 1 of the built-in AMS
  ([bambuddy 3558](https://github.com/maziggy/bambuddy/pull/3558)).
- **Model codes** in Bambu Studio: N10 is the H3C, N11 the P3C. **Serials**: 32X and 331
  ([Bambuddy](https://wiki.bambuddy.cool/reference/printers/), and Bambu Studio's own files).

## Where printshop stands today

- `model_of_serial` returns "" for 32X and 331, which the wizard lets through. So an H3C or P3C can
  be connected as whichever printer was picked, with that one's upkeep and parts.
- `feeding` ignores units 4 to 127 and trays past 3, so it never marks a built-in slot.
- `is_occupied` returns None for units 32 and 33.
- `view_unit` reads humidity from the unit, so none would show.
- `AMS_MODELS` has no 6 or 7, so the unit would have no name.
- `AmsArt.svelte` draws one or four slots.
- `nozzles` in `models.py` is written for two named nozzles.
- Upkeep comes due by prints, days or hours printed a day. Only the Z grease job listens to a printer
  warning (`GREASE_Z`). Nothing comes due after a total of hours, as the filter needs.
- The warning codes for the axes, belts, rack and filter are in [research.md](research.md).

## From the owner

- Maintenance pages: received 2026-12-27, summed up above.
- What's in each box: received 2026-12-27, summed up above.
- Accessories for both: received 2026-12-27, summed up above.
- Helpful, not essential: the store's "Spare Parts" pages. The H3C's plate size is in [research.md](research.md).
- Pictures of both, for the drawings: received 2026-12-27, described above.
- If the user who asked is willing: a report from each printer, private details removed, idle and
  during a print that changes tools.
