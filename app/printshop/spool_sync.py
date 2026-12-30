"""
Brings the library up to date with what the printer and Bambu's Filament Manager report.

A spool can be known here from an order or by hand, then turn up in the AMS with a tag, then in Bambu's account.
The work is in recognizing that those are one spool, and in deciding whose weight to believe.
"""

import json
import re

from .catalog import find_color, hex_colors
from .common import log, number, today
from .library import mark_open, new_spool, same_filament, slot_key, tray_key
from .printers import FIRST_ID

WOBBLE = 10  # grams; the printer's estimate can go up by this much and still be right
BAMBU_NAMES = ("bambu", "bambulab", "bambu lab")


def clean_tag(value):
    """A tag's number. The printer sends all zeros for a spool without one."""
    value = str(value or "").strip().upper()
    return value if value.strip("0") else ""


def find_twin(library, line, color, hexes, left, from_cloud):
    """
    A spool entered by hand or from an order that this newly seen one must be, so it isn't listed twice:
    same filament, no tag yet, and either unopened or with about the same amount left.
    """

    def could_be(spool):
        if spool["rfid"] or spool["state"] == "finished" or (from_cloud and spool["cloud_id"] is not None):
            return False
        if not same_filament(spool, line, color, hexes):
            return False
        unopened = spool["state"] in ("sealed", "ordered")
        return unopened or left is None or abs(spool["left"] - left) <= 150

    # Something new in Bambu's library is most likely a delivery; something new in the AMS, a spool already here
    likely = ("ordered", "sealed", "open") if from_cloud else ("open", "sealed", "ordered")
    candidates = filter(could_be, library.spools)
    return min(candidates, key=lambda s: (likely.index(s["state"]), s["added"]), default=None)


def merge_spools(library, keep, extra):
    """Two entries turned out to be one spool."""
    for field in ("rfid", "left", "weighed", "state"):
        keep[field] = extra[field]
    keep["seen"] = keep["seen"] | extra["seen"]
    for field in ("place", "price", "link", "opened", "dried", "note", "tare", "color"):
        keep[field] = keep[field] or extra[field]
    for slot, spool_id in library.data["slots"].items():
        if spool_id == extra["id"]:
            library.data["slots"][slot] = keep["id"]
    library.spools.remove(extra)


def take_reading(spool, source, grams, reloaded=False):
    """
    A new weight from the "printer" or the "cloud". If the spool was weighed by hand, that weight stays and
    only what has been used since is subtracted. `reloaded` is for a spool that was used up and is in a slot again.
    Returns whether anything changed.
    """
    last = spool["seen"].get(source)
    if grams is None or grams == last:
        return False
    if source == "printer":
        # 0 can be what it says before the spool has been read
        if last and not reloaded and ("expected" in spool["seen"] or grams > last + WOBBLE):
            return doubt_reading(spool, last, grams)
        spool["seen"].pop("expected", None)
    if spool["weighed"] and last is not None and last < grams <= last + WOBBLE:
        return False  # and the lower reading stays the one to subtract from, or the same grams would come off twice
    spool["seen"][source] = grams
    went_up = last is not None and grams > last
    printer_reports_it = source == "cloud" and "printer" in spool["seen"]

    if spool["weighed"]:
        if printer_reports_it and spool["rfid"]:
            return True  # don't subtract the same print twice
        if last is None:
            return True  # the first reading since weighing is only a starting point
        if not went_up:
            spool["left"] = max(0, round(spool["left"] - (last - grams), 1))
            return True
        spool["weighed"] = ""  # refilled, or corrected in Bambu
    is_doubted = "expected" in spool["seen"]  # and Bambu's cloud may have the same estimate from the printer
    if printer_reports_it and grams >= spool["left"] and (is_doubted or not went_up):
        return True  # the printer's own number is newer than the copy in Bambu's cloud
    spool["left"] = min(grams, spool["total"])
    return True


def doubt_reading(spool, last, grams):
    """
    A roll with a tag never gains filament, but turning a printer off and on can bring back an estimate from days ago.
    So when the estimate goes up, only what's used from then on is subtracted. `expected` is what the printer would say
    if it hadn't gone up: once it says about that, it has corrected itself. Returns whether anything changed.
    """
    seen = spool["seen"]
    expected = seen.pop("expected", last)
    used = max(0, last - grams)
    if grams <= expected + WOBBLE:
        used = max(0, expected - grams)
    else:
        seen["expected"] = max(0, expected - used)
        if last < grams <= last + WOBBLE:
            return False  # and the lower reading stays the one to subtract from
    seen["printer"] = grams
    spool["left"] = max(0, round(spool["left"] - used, 1))
    return True


# ── the printer ──


def from_printer(library, trays, printer=FIRST_ID):
    """`trays` is {slot: tray} from printer.parse_tray(), for every slot of that printer."""
    with library.lock:
        changes = [update_slot(library, slot, tray, printer) for slot, tray in trays.items()]
        changes.append(note_gone(library, trays, printer))
        if any(changes):
            library.save()


def update_slot(library, slot, tray, printer=FIRST_ID):
    """Returns whether anything changed."""
    slots, slot = library.data["slots"], slot_key(printer, slot)
    if not tray.get("loaded"):
        return slots.pop(slot, None) is not None
    if tray["rfid"]:
        if tray["rfid"] in library.data.get("hidden", []):
            return False
        changed = update_tagged_spool(library, tray, printer)
        return slots.pop(slot, None) is not None or changed
    if slot in slots and library.data.get("slot_tray", {}).get(slot) != tray_key(tray):
        del slots[slot]  # a different filament was set for this slot
        return True
    return False


def update_tagged_spool(library, tray, printer=FIRST_ID):
    changed = reloaded = False
    spool = library.find_by("rfid", tray["rfid"])
    moved = bool(spool) and last_seen_in(spool) != printer
    if not spool:
        changed = True
        spool = find_twin(library, tray["line"], tray["color"], tray["hex"], tray["left"], from_cloud=False)
        if spool:
            spool["rfid"] = tray["rfid"]
            mark_open(spool)
        else:
            spool = add_from_tray(library, tray)
    elif spool["state"] == "finished":
        # It stays finished unless it was taken out and put back with filament on it. In another printer, it was.
        if not ((spool.get("gone") or moved) and tray["left"]):
            return changed
        changed = reloaded = True
        mark_open(spool)
    elif spool["state"] in ("sealed", "ordered"):
        changed = True
        mark_open(spool)
    if last_seen_in(spool) != printer:
        changed, spool["seen_in"] = True, printer
    if spool.get("empty"):  # there's filament in the slot again
        changed = reloaded = True
        spool["empty"] = ""
    # A spool that was just put in can briefly report 0 before it has been read
    if tray["left"] == 0 and spool["left"] > 50:
        return changed
    return take_reading(spool, "printer", tray["left"], reloaded) or changed


def add_from_tray(library, tray):
    total = tray["total"] or 1000
    spool = new_spool(
        brand="Bambu Lab",
        line=tray["line"],
        type=tray["type"],
        color=tray["color"],
        hex=tray["hex"],
        clear=tray["clear"],
        total=total,
        left=total if tray["left"] is None else min(tray["left"], total),
        rfid=tray["rfid"],
        opened=today(),
    )
    library.spools.append(spool)
    return spool


def last_seen_in(spool):
    """The printer that last had a spool."""
    return spool.get("seen_in") or FIRST_ID


def note_gone(library, trays, printer=FIRST_ID):
    """
    Marks finished spools that are in no slot any more. Only the printer that last had one can tell. Returns whether
    anything changed.
    """
    if not trays:
        return False
    loaded = {tray.get("rfid") for tray in trays.values() if tray.get("loaded")}
    gone = [
        s
        for s in library.spools
        if s["state"] == "finished" and s["rfid"] not in loaded and not s.get("gone") and last_seen_in(s) == printer
    ]
    for spool in gone:
        spool["gone"] = True
    return bool(gone)


def ran_out(library, spool_ids):
    """These ran out during a print, whatever the estimate says is left on them."""
    with library.lock:
        found = [s for s in map(library.find, spool_ids) if s and s["state"] != "finished"]
        for spool in found:
            spool["empty"] = today()
        if found:
            library.save()


def restore_deleted(library, slot, trays, printer=FIRST_ID):
    """Brings back a tagged spool that was deleted here but is loaded in the printer."""
    tag = (trays.get(slot) or {}).get("rfid")
    with library.lock:
        library.data["hidden"] = [h for h in library.data.get("hidden", []) if h != tag]
        library.save()
    from_printer(library, trays, printer)


# ── Bambu's Filament Manager ──


def from_cloud(library, entries, printers=()):
    """`entries` is everything in the account's filament library, as Bambu sends it. `printers` are the owner's."""
    with library.lock:
        before = json.dumps(library.data, sort_keys=True)
        hidden = library.data.get("hidden", [])
        present = set()
        for entry in entries:
            if entry.get("id") is None:
                continue
            present.add(entry["id"])
            tag = clean_tag(entry.get("RFID"))
            if entry["id"] not in hidden and not (tag and tag in hidden):
                update_from_entry(library, entry, tag, printers)
        for spool in library.spools:
            if spool.get("cloud_id") is not None and spool["cloud_id"] not in present:
                spool["in_bambu"], spool["mount"] = False, ""
        if json.dumps(library.data, sort_keys=True) != before:
            library.save()


def update_from_entry(library, entry, tag, printers=()):
    listed, tagged = library.find_by("cloud_id", entry["id"]), library.find_by("rfid", tag)
    if listed and tagged and listed is not tagged and not listed["rfid"]:
        merge_spools(library, listed, tagged)
    spool = listed or tagged

    details, known = describe_entry(entry)
    weight, full_weight = number(entry.get("netWeight")), number(entry.get("totalNetWeight"))
    in_printer = bool(entry.get("inPrinter"))

    if spool is None and details["brand"] == "Bambu Lab":
        color = known["name"] if known else ""
        spool = find_twin(library, details["line"], color, details["hex"], weight, from_cloud=True)
        if spool and spool["state"] == "ordered":  # it was scanned or added in Bambu's app, so it has arrived
            is_full = (weight or 0) >= (full_weight or spool["total"])
            spool["state"] = "sealed" if is_full and not in_printer else "open"

    is_new = spool is None
    if is_new:
        spool = new_spool(note=str(entry.get("note") or "")[:1000])
    if not details["hex"] and known:
        details["hex"] = known["hex"]
    details["total"] = full_weight or spool["total"]

    # Follow Bambu's value unless it was changed here
    last = spool.get("bambu") or {}
    for field, value in details.items():
        if is_new or last.get(field) != value:
            spool[field] = value
    spool["bambu"] = details

    if is_new or not spool["color"]:
        spool["color"] = known["name"] if known else spool["color"]
        spool["clear"] = known["clear"] if known else is_see_through(entry)
    spool["cloud_id"], spool["in_bambu"] = entry["id"], True
    spool["rfid"] = spool["rfid"] or tag
    if is_new or spool["state"] != "finished":  # a finished spool keeps what was left on it
        take_reading(spool, "cloud", weight)
    spool["left"] = min(spool["left"], spool["total"])

    if is_new:
        if entry.get("depleted") or spool["left"] <= 0:
            spool["state"] = "finished"
        elif spool["left"] >= spool["total"] and not in_printer:
            spool["state"] = "sealed"
        library.spools.append(spool)
    spool["mount"] = slot_of(entry, printers)


def describe_entry(entry):
    """-> (the fields that follow Bambu, the catalog color if it's one of theirs)"""
    hexes = hex_colors(entry.get("colors") or [entry.get("color")])
    line = str(entry.get("filamentName") or entry.get("filamentType") or "").strip()
    line = re.sub(r"\s+@.*$", "", line)  # "PLA Basic @BBL P2S"
    line = re.sub(r"^Bambu( Lab)?\s+", "", line) or "Filament"
    brand = str(entry.get("filamentVendor") or "").strip()
    known = None
    if brand.lower() in BAMBU_NAMES:
        brand = "Bambu Lab"
        known = find_color(entry.get("filamentId"), str(entry.get("trayIdName") or ""), line, hexes)
    details = {
        "brand": brand,
        "line": known["line"] if known else line,
        "type": str(entry.get("filamentType") or ""),
        "hex": hexes,
    }
    return details, known


def is_see_through(entry):
    """Colors are RRGGBBAA, and anything but FF at the end is see-through."""
    return str(entry.get("color") or "").strip("#")[6:8].upper() not in ("", "FF")


def slot_of(entry, printers=()):
    """
    Where Bambu's app says a spool is. That's an AMS and a slot, which every printer has. So with several printers it
    only counts if something in the entry is a printer's serial number: a guess could take filament off a wrong spool.
    """
    if not (entry.get("inPrinter") and entry.get("amsId") is not None and str(entry.get("slotId") or "")):
        return ""
    slot = f"{entry['amsId']}-{entry['slotId']}"
    if len(printers) < 2:
        return slot_key(printers[0]["id"] if printers else FIRST_ID, slot)
    said = {str(value) for value in entry.values()}
    return next((slot_key(p["id"], slot) for p in printers if p.get("serial") in said), "")


def tell_fields(entries):
    """What Bambu calls the fields of a spool that's in a printer, never what's in them, to see if one is the printer."""
    entry = next((e for e in entries if e.get("inPrinter")), None)
    if entry:
        log("cloud: a spool in a printer has", ", ".join(sorted(map(str, entry))))
    return bool(entry)
