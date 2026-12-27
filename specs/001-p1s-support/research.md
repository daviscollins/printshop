# Research: Bambu Lab P1S Support

Date: 2026-12-26. Bambu's wiki and store refuse automated reading (HTTP 402), so nothing here was
read from an official page. Facts marked **Confirm** need the owner to check them against Bambu
before they ship.
On 2026-12-26 the owner copied in Bambu's P1 series maintenance page, which confirms the upkeep rows.

## P1S facts

| Fact | Finding | Source | Confidence |
|---|---|---|---|
| Serial prefix | P1S `01P`, P2S `22E`; P1P `01S` | [community decoder](https://forum.bambulab.com/t/serial-number-decoder/205244) | Community |
| X rods | Carbon; isopropyl alcohol only, never lubricated; check monthly | Bambu's P1 maintenance page | Confirmed |
| Z screws | Grease every 3 months | Bambu's P1 maintenance page | Confirmed |
| Carbon filter | Not on the maintenance page, so no job for it | Bambu's P1 maintenance page | Confirmed |
| Y and Z smooth rods | Clean monthly and coat again; anti-rust every 3 months; fans weekly | Bambu's P1 maintenance page | Confirmed |
| In the box | 0.4 mm stainless steel hotend, textured PEI plate, unclogging pin, power cable, an accessory box that isn't itemized, and a PLA spool except with the AMS 2 Pro combo (store's box pictures, from the owner) | [search results](https://wiki.bambulab.com/en/p1/manual/p1s-acc-in-the-box), third party | **Confirm** |
| Combo AMS | Original AMS; newer bundles unknown | same | **Confirm** |
| Access code, IP | Settings, then WLAN, on the screen | search summaries of third-party guides, from the owner | Accepted, not from Bambu |
| Serial number | QR code sticker inside the printer, upper right; the box; Bambu Handy. Starts `01P` | the same | Accepted, not from Bambu |
| Status reports | P1 sends only what changed; do not ask for a full one within 5 minutes (stated for P1P) | [OpenBambuAPI](https://github.com/Doridian/OpenBambuAPI/blob/main/mqtt.md) | Good |
| Chamber temperature | Not a real reading on P1 | [ha-bambulab](https://github.com/greghesp/ha-bambulab) | Good |
| AMS `info` field | Unknown whether a P1S with an original AMS sends it | none | Unknown |
| Front | Screen with buttons top left, name top right, glass door with a handle on the right | store photo, from the owner | Confirmed |
| Hotends | 0.2 mm stainless; 0.4, 0.6, 0.8 mm hardened; 0.4 mm stainless in the box | store's tables, from the owner | Confirmed |

## Decisions

### Telling which printer it is
- **Decision**: by the first three characters of the serial number the owner types. Known other
  model: refuse. Unknown prefix: the owner's pick stands.
- **Rationale**: needs no connection and sends the printer nothing new.
- **Rejected**: the `get_version` request, which names the model but breaks the constitution's
  "nothing but a status request".

### Where the model lives
- **Decision**: `model` in `data/printer.json`, which may hold a model and no connection.
- **Rationale**: one file for the one default printer; the printer thread already watches it.
- **Rejected**: `settings.json` (guest-visible view, and splits the printer across two files); a
  list of printers (several printers are out of scope).

### Describing models
- **Decision**: `app/printshop/models.py` for what the server decides (serial prefix, upkeep, box
  contents, readings, report limits) and `web/src/lib/models.ts` for what only the page shows
  (name, picture, connection help, hotend and hardware choices). Same ids, with a test.
- **Rationale**: FR-017 with no new request or loader.
- **Rejected**: sending every description from the server (the demo would have to copy drawings'
  and help text's data); a plugin or config-file system (nothing needs it).

### Upkeep per printer
- **Decision**: `care.json` keeps `done` and `since` for the current model and shelves them under
  `shelved.<model>` on a change. Account prints whose serial prefix is another model's are left
  out of the hours.
- **Rationale**: nothing existing moves; upkeep on the old machine does not count for the new one.

### Reports that only hold changes
- **Decision**: a tray reported as only `id` and `state` replaces what is known only if the slot
  bits do not say a spool is there; otherwise it is merged. Only for models that report partially:
  the P2S behaves as before. Such a model also drops a tray whose slot bit goes off.
- **Rationale**: today it always replaces, which could blank a loaded slot on a P1S.
- **Decision**: ask for a full report at most once in 5 minutes for models that need it, keeping
  what is known across a short reconnect.

### Hotends that do not interchange
- **Decision**: nozzle parts carry `fits`. Empty means saved before this feature, so P2S.
- **Rationale**: without it a P1S stock hotend merges with an identical-looking P2S one.

### Sign-in and connection from the page
- **Decision**: owner-only routes; secrets are accepted and never returned; only private IP
  addresses; a kept access code is sent only to a printer whose certificate matches the saved one.
- **Rationale**: otherwise changing the address would send the saved code to another device.
- `connect.sh` and `connect.py` are removed (FR-002).

## Risks

- No P1S: reports are made up from published descriptions.
- Newer P1S firmware may limit local reading without LAN Only or Developer Mode (unconfirmed).
- A P1S that omits the AMS `info` field will not add its AMS by itself; it is added by hand.
- Picking the wrong model and switching back leaves that model's kept printer, stock plate and
  hotend as spares. Lowest priority; they can be deleted.
