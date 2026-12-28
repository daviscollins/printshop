# Research: H3C and P3C

Neither printer has been seen. "Studio" is Bambu Studio's source and printer files, "ha" is
greghesp/ha-bambulab, "bambuddy" is maziggy/bambuddy. ha has a captured H3C report, taken idle.
bambuddy's authors checked their reading against a real H3C while it printed. **No full P3C
report was found**: ha's is made up from the H3C's, and only its issues quote real ones in part. What Bambu's own pages say is in
[printer-notes.md](./printer-notes.md).

## Telling the printers apart

- **Decision**: serials starting `32X` are an H3C, `331` a P3C.
- **Why**: Studio's own files say so (`sn_prefix` in
  [N10.json](https://github.com/bambulab/BambuStudio/blob/master/resources/printers/N10.json) and
  `N11.json`), which is better than the community lists the spec rested on.

## Which slot is being printed from

- **Decision**: a slot is marked only when three things agree: the printer is printing,
  `ams.tray_now` isn't 255 and equals the low byte of `device.extruder.info[0].snow`, and no tool
  change is under way (`device.nozzle.src_id` equals `tar_id`). `snow`'s high byte then gives the
  unit. Otherwise nothing is marked until a later report.
- **Why**: neither field is enough. `tray_now` is a bare slot number, and filament fed from outside
  reports 0, the same as slot 1. `snow` names the unit too, but names the *next* slot before the
  change is done. Source: [bambuddy 3558](https://github.com/maziggy/bambuddy/pull/3558), still
  open, checked by its author on about 32,000 captured H3C reports.
- **Rejected**: `snow` alone, as for the X2D, since it would credit a print to a spool early.
  bambuddy's keeping of the last slot through a change, since showing none is what the spec asks for.
- **Unit numbers**: 32 and 33 built in, 0-3 and 128 up external, 247-255 fed from outside. A `snow`
  of 0xFF00 is outside filament on tool 1; 0xFF and 0xFFFF are nothing.

## Which slots hold a spool

- **Decision**: built-in slots use `tray_exist_bits` from bit 28 (AMS 3H) and bit 37 (AMS 3P).
- **Why**: Studio's `DevAms::GetTrayId`, and the H3C capture agrees (`30000000` is slots 1 and 2).
  The type comes from the unit's `info`, never from its number, as the P3C's number has one source.

## The tools

- **Decision**: a tool is known by `addr_id` (0 is tool 1), not `id`. In the rack `id` is
  16 + `addr_id`; on the head it is below 16. So the mounted tool is the entry with `id` below 16.
- **Why**: Studio and ha both read it so. This was the main open question.
- **Temperature**: the low 16 bits of the mounted tool's own `temp`. The top-level `nozzle_temper`
  can follow a parked tool ([ha 2490](https://github.com/greghesp/ha-bambulab/issues/2490)). With no
  tool mounted, no temperature is shown.
- **Fitted or not**: `exist` has a bit for each `id`. A position with no bit is empty.
- **What it is**: `type` such as `HS01`. The first letter is `H` for a nozzle, `C` for a cutter. The
  second is the flow: `S` standard, `H` high, `U` high for 1.75 mm TPU, `T` for 2.85 mm. The last
  two are the material, as on the X2D. A drawing tool's code wasn't found, so any other letter is
  shown as "Not a print tool".
- **Hours**: `p_t`, in seconds. Studio's source says so.
- **Changed-only reports**: ha handles reports with only one tool in them. **Decision**: merge
  `device.nozzle.info` by `addr_id` and `vir_slot` by `id`. That is right whether reports are whole or
  not. When a tool is reported on the head, any other thought to be there no longer is.

## Following a tool from report to Equipment

- **Decision**: each tool is an item of a new kind, `tool`, matched to a report in this order:
  1. the item with the reported `sn`;
  2. the item already at that position;
  3. a tool for this printer that is here, off it, and has no `sn` yet;
  4. a new item.
- **Why**: the starter kit's nine and the owner's sixth are then found, not doubled.
- **Open**: whether `sn` belongs to the tool or to the hotend in it. ha treats it as the hotend's.
  Rule 2 covers both: a new `sn` at a position keeps the item and its notes, as changing a hotend is
  commoner than changing a tool. If it turns out wrong, only that rule changes.
- **Rejected**: the `nozzle` kind that hotends use. It merges identical ones, allows one size at a time,
  and takes the oldest off, all wrong here.

## Filament fed past the AMS

- **Decision**: `vir_slot` id 255 is tool 1, 254 tool 2 and so on down. It is loaded when it names a
  filament (`tray_info_idx` or `tray_type`). It is shown on the tool only, never as a slot.
- **Why**: an H3C reports an empty one with `state` 1, so `state` can't be used alone
  ([ha 2535](https://github.com/greghesp/ha-bambulab/issues/2535)).

## Humidity, temperature and drying

- **Decision**: read `zone_info`. A zone is drying only if bits 4-7 of its `info` are 1 (checking) or
  2 (drying). `dry_time` is the minutes left, and is shown only then.
- **Why**: the captured H3C reports `dry_time: 8` for both zones with nothing drying, so reading it as
  other AMS units are read would always say "Drying, 8 min left".
- **The P3C's dryer**: Studio takes a zone of exactly two slots to be one that dries. The same test
  tells whether a P3C has the optional dryer.

## Upkeep the printer asks for

Bambu's public list of warnings, read for both serials, has the same codes for both:

| Code | Says | Job |
|---|---|---|
| `0501-0400-0003-0002` | Threaded rods need lubrication | Z screws |
| `0501-0400-0003-0004` | Lubricate X rails, Y and Z rods | Axes |
| `0501-0400-0003-0005` | Lubricate rack, tool lock pin, idlers | Rack |
| `0300-1000-0002-0001`, `0300-1100-0002-0001` | X or Y belt may be loose | Belts |
| `0300-2000-0001-0003`, `0300-2000-0001-0004` | X or Y homing: belt may be loose | Belts |
| `1A00-E400-0001-0062` | Rack belt may be loose | Belts |
| `2900-0000-0003-0001` | Filter life is low | Filter |

- **Decision**: a job lists the codes it answers. Axes and belts have no date until one arrives. The
  first code is already used for the Z screws of other printers, so that check becomes general.
- `health_codes` stops at six warnings. Upkeep gets all of them, or a seventh could hide a job.
- **P3C's Z tensioner screws**: printshop can't tell whether they're fitted, so "every 2 months if you
  fitted them" goes in the belt job's text. **Rejected**: a job of its own, wrong for most owners.
- **Filter**: counts hours printed since the first known print, or since it was last changed.

## Plates

- **Decision**: H3C 330, P3C 256.
- **Why**: Studio gives the H3C 330 × 320 and the same plate picture size as the H2C (330), where the
  H2D and H2S have 350. The P3C uses the 256 one, like the X2D.
- So an H2C plate probably fits an H3C, and an H2D's doesn't. It is still a deduction, so an order that
  names only "H2" is offered with a note, not counted as fitting.
- Studio lists the 3D Effect plate as unsupported on the P3C while Bambu's store sells it for it. The
  store is followed, as printshop already does for the X2D.

## Hotends and tools as parts

- **Decision**: spare hotends for both share one group, `H3C`, as they're sold as "H3C/P3C". Tools
  carry their own printer.

## Installations already connected as another model

- **Decision**: at start and in setup, compare the saved serial's model with the saved model. If they
  differ, the owner sees which printer it is and one button to switch. Nothing switches by itself.
- **Why**: a switch changes equipment and upkeep, and the owner should see it happen. The connection
  is kept, since the serial matches the new model.
- **Print log**: entries carry the wrong model, so the hours would vanish. On this switch only, they
  are relabeled, unless the account's history shows a printer that really is the old model.
- **Rejected**: correcting it silently in `migrate()`.

## Still unknown

None of these blocks the work. Each has a safe outcome if the guess is wrong.

| Unknown | If wrong |
|---|---|
| Everything about a real P3C's reports | The type and flat slots are Studio's; the rest is shared with the H3C |
| Whether `sn` is the tool's or the hotend's | A note stays with a position instead of a tool |
| How a drawing tool is reported | Shown as "Not a print tool" |
| Where the connection details are on screen | The wizard's wording needs a fix |
| What Bambu's account calls a built-in slot | A spool's place comes from the printer only |

A report from each printer would settle the first three.
