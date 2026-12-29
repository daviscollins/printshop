"""Every spool, and which one is in which AMS slot. Saved in data/library.json."""

import copy
import re
import threading
import time

from .catalog import hex_color, hex_colors
from .common import check_link, is_date, new_id, number, read_json, text, today, write_json
from .printers import FIRST_ID

KEEP_BACKUPS = 30
STATES = ("ordered", "sealed", "open", "finished")
EDITABLE = {  # field: longest text
    "brand": 60,
    "line": 60,
    "type": 30,
    "color": 60,
    "place": 60,
    "link": 500,
    "note": 1000,
    "opened": 10,
    "dried": 10,
}
FINISHES = ("regular", "silk", "matte", "metallic", "glow")
LOOK_COLORS = {"hex": (1, 8), "glitter": (0, 4), "specks": (0, 4)}  # field: fewest and most
LOOK_FLAGS = ("split", "clear", "fiber")


def new_spool(**fields):
    spool = {
        "id": new_id(),
        "brand": "",
        "line": "",
        "type": "",
        "color": "",
        "hex": [],
        "clear": False,
        "total": 1000,
        "left": 1000,
        "tare": None,
        "state": "open",
        "place": "",
        "price": None,
        "link": "",
        "opened": "",
        "dried": "",
        "note": "",
        "rfid": "",
        "cloud_id": None,
        "in_bambu": False,
        "weighed": "",
        "seen": {},
        "added": today(),
        "finished": "",  # the date it was finished
        "empty": "",  # the date it was seen to run out, until the owner says what became of it
    }
    return spool | fields


def mark_open(spool):
    spool["state"] = "open"
    spool["opened"] = spool["opened"] or today()
    unfinish(spool)


def unfinish(spool):
    spool["finished"] = spool["empty"] = ""
    spool.pop("gone", None)  # it was seen in no slot after being finished


def mark_finished(spool):
    spool["state"], spool["finished"], spool["empty"] = "finished", today(), ""
    spool.pop("gone", None)


def kind_of(spool):
    """Spools of the same filament share this, as the page counts them."""
    color = spool["color"].strip() or ",".join(spool["hex"])
    return f"{spool['brand'].strip()}|{spool['line'].strip()}|{color}".lower()


def clean_look(look):
    """
    How the owner says a filament looks: its colors, whether they're side by side, its finish and its flecks. Only the
    fields that are known are kept, and one that's missing is left as printshop would draw it anyway.
    """
    wrong = ValueError("That look couldn't be saved")
    if not isinstance(look, dict):
        raise wrong

    def color(value):
        if isinstance(value, str) and re.fullmatch(r"#[0-9a-fA-F]{6}", value):
            return hex_color(value)
        raise wrong

    clean = {}
    for field, (fewest, most) in LOOK_COLORS.items():
        if field in look:
            if not isinstance(look[field], list) or not fewest <= len(look[field]) <= most:
                raise wrong
            clean[field] = [color(value) for value in look[field]]
    for field in LOOK_FLAGS:
        if field in look:
            if not isinstance(look[field], bool):
                raise wrong
            clean[field] = look[field]
    if "finish" in look:
        if look["finish"] not in FINISHES:
            raise wrong
        clean["finish"] = look["finish"]
    if "shimmer" in look:
        clean["shimmer"] = color(look["shimmer"])
    return clean


def same_filament(spool, line, color, hexes):
    if spool["line"].lower() != line.lower() or spool["brand"] not in ("Bambu Lab", ""):
        return False
    same_name = bool(color) and spool["color"].lower() == color.lower()
    return same_name or (bool(hexes) and spool["hex"] == hexes)


def slot_key(printer, slot):
    """What a printer's slot goes by in `slots`, `slot_tray` and `mount`. Every printer has a 0-0."""
    return slot if printer == FIRST_ID else f"{printer}/{slot}"


def tray_key(tray):
    """What's set for a slot on the printer. When this changes, a different spool was put in."""
    tray = tray or {}
    return f"{tray.get('line') or ''}|{','.join(tray.get('hex') or [])}"


class Library:
    """Hold `lock` while reading or changing `data`, and call save() after a change."""

    def __init__(self, folder):
        self.file = folder / "library.json"
        self.backups = folder / "backups"
        self.lock = threading.RLock()
        self.data = read_json(self.file) or {"version": 2, "low": 200, "slots": {}, "spools": []}
        self.rev = int(time.time() * 1000)

    @property
    def spools(self):
        return self.data["spools"]

    def save(self):
        self.rev += 1
        if self.file.exists():
            self.back_up()
        write_json(self.file, self.data)

    def back_up(self):
        """Once a day, before the first change."""
        self.backups.mkdir(exist_ok=True)
        backup = self.backups / f"library-{today()}.json"
        if backup.exists():
            return
        backup.write_bytes(self.file.read_bytes())
        for old in sorted(self.backups.glob("library-*.json"))[:-KEEP_BACKUPS]:
            old.unlink()

    def find(self, spool_id):
        return next((s for s in self.spools if s["id"] == spool_id), None)

    def find_by(self, field, value):
        return next((s for s in self.spools if value and s.get(field) == value), None)

    def require(self, spool_id):
        spool = self.find(spool_id)
        if not spool:
            raise ValueError("That spool no longer exists")
        return spool

    # ── changes from the page ──

    def edit(self, body):
        """
        Adds a spool, or changes the one with the given id. `look` says how its filament looks from now on, and `reset`
        forgets that, writing any `hex` sent along to every spool of the filament.
        """
        look = None if body.get("look") is None else clean_look(body["look"])
        if look is not None and body.get("reset"):
            raise ValueError("A look can't be saved and reset at once")
        with self.lock:
            old = self.require(body["id"]) if body.get("id") else None
            spool = copy.deepcopy(old) if old else new_spool()
            self.apply_edit(spool, body)
            if old:
                self.spools[self.spools.index(old)] = spool
            else:
                spool["weighed"] = ""
                self.spools.append(spool)
            if look is not None:
                self.data.setdefault("looks", {})[kind_of(spool)] = look
            elif body.get("reset"):
                self.reset_look(spool, "hex" in body)
            self.save()
            return {"id": spool["id"]}

    def reset_look(self, spool, recolor):
        """`recolor` gives every spool of the filament this one's colors, which are then the maker's own."""
        kind = kind_of(spool)
        self.data.get("looks", {}).pop(kind, None)
        if recolor:
            for other in self.spools:
                if kind_of(other) == kind:
                    other["hex"], other["clear"] = list(spool["hex"]), spool["clear"]

    @staticmethod
    def apply_edit(spool, body):
        for field, length in EDITABLE.items():
            if field in body:
                spool[field] = text(body[field], length)
        check_link(spool["link"])
        for field in ("opened", "dried"):
            if spool[field] and not is_date(spool[field]):
                raise ValueError("Dates need to look like 2026-12-24")
        if "hex" in body:
            spool["hex"] = hex_colors((body["hex"] or [])[:8])
        if "clear" in body:
            spool["clear"] = bool(body["clear"])
        if body.get("state") in STATES and body["state"] != spool["state"]:
            if body["state"] == "finished":
                mark_finished(spool)
            else:
                unfinish(spool)
                spool["state"] = body["state"]
        for field in ("total", "tare", "price", "left"):
            if field not in body:
                continue
            value = number(body[field])
            if body[field] not in (None, "") and (value is None or value < 0):
                raise ValueError("Weights and prices need to be positive numbers")
            if field == "left" and value is not None and value != spool["left"]:
                spool["weighed"] = today()
            if value is not None or field in ("tare", "price"):  # these two can be cleared
                spool[field] = value
            if field == "left" and value:
                spool["empty"] = ""  # the owner says there's some on it
        if not spool["line"]:
            raise ValueError("Pick a material first")
        spool["total"] = spool["total"] or 1000
        spool["left"] = min(spool["left"], spool["total"])

    def use(self, body):
        """Takes off what a print used."""
        grams = number(body.get("grams"))
        if grams is None or grams <= 0:
            raise ValueError("Enter how many grams were used")
        with self.lock:
            spool = self.require(body.get("id"))
            spool["left"] = max(0, round(spool["left"] - grams, 1))
            spool["weighed"] = today()
            about = {key: spool[key] for key in ("line", "color", "hex")}  # kept should the spool be deleted
            self.data.setdefault("used", []).append({"spool": spool["id"], "grams": grams, "at": time.time()} | about)
            if spool["state"] in ("sealed", "ordered"):
                spool["state"], spool["opened"] = "open", today()
            self.save()

    def finish(self, body):
        """Puts a spool away as used up. Says how many more of its filament are here and on the way."""
        with self.lock:
            spool = self.require(body.get("id"))
            if spool["state"] != "finished":
                mark_finished(spool)
                self.data["slots"] = {slot: i for slot, i in self.data["slots"].items() if i != spool["id"]}
                self.save()
            states = [s["state"] for s in self.spools if s is not spool and kind_of(s) == kind_of(spool)]
        return {"more": sum(state in ("sealed", "open") for state in states), "coming": states.count("ordered")}

    def reopen(self, body):
        with self.lock:
            spool = self.require(body.get("id"))
            if spool["state"] == "finished":
                mark_open(spool)
                self.save()

    def delete(self, body):
        with self.lock:
            spool = self.find(body.get("id"))
            if not spool:
                return
            # Remember it, or the next sync would bring it straight back
            for field in ("rfid", "cloud_id"):
                if spool.get(field):
                    self.data.setdefault("hidden", []).append(spool[field])
            self.spools.remove(spool)
            self.data["slots"] = {slot: i for slot, i in self.data["slots"].items() if i != spool["id"]}
            self.save()

    def assign_slot(self, slot, spool_id, tray, printer=FIRST_ID):
        """Says which spool is in a slot, for spools without a Bambu tag. No spool id empties it."""
        if not re.fullmatch(r"\d{1,3}-\d{1,3}", slot or ""):
            raise ValueError("Unknown slot")
        slot = slot_key(printer, slot)
        with self.lock:
            spool = self.require(spool_id) if spool_id else None
            slots = {s: i for s, i in self.data["slots"].items() if i != spool_id and s != slot}
            self.data["slots"] = slots
            if spool:
                slots[slot] = spool_id
                self.data.setdefault("slot_tray", {})[slot] = tray_key(tray)
                if spool["state"] != "open":
                    mark_open(spool)
            self.save()

    def set_low(self, body):
        """The weight below which a spool counts as running low."""
        grams = number(body.get("low"))
        if grams is None or grams < 0:
            raise ValueError("Enter a weight in grams")
        with self.lock:
            self.data["low"] = grams
            self.save()

    # ── orders ──

    def owned(self, line, color, hexes):
        """How many spools of a filament are here and on the way."""
        with self.lock:
            states = [
                s["state"] for s in self.spools if s["state"] != "finished" and same_filament(s, line, color, hexes)
            ]
        coming = states.count("ordered")
        return {"have": len(states) - coming, "coming": coming}

    def orders_arrived(self):
        with self.lock:
            arrived = [s for s in self.spools if s["state"] == "ordered"]
            for spool in arrived:
                spool["state"] = "sealed"
            self.save()
        return {"arrived": len(arrived)}
