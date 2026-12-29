"""
The owner's printers: the list in data/printer.json, and what follows each of them.

The first printer's fields are at the top of the file, where they were when there could be only one, so an older
printshop still reads them. The others are under `more`, with the same fields. Elsewhere, too, what isn't marked with a
printer is the first one's.
"""

import threading

from .common import load_json, read_json, write_json
from .models import FIRST

FIRST_ID = "first"
NEW = "new"  # what the page sends as the id of one to add
SHARED = ("more", "removed")  # at the top of the file, but not the first printer's
FOLLOWED = ("model", "ams", "ip", "serial", "code", "pin")  # what a connection has to start over for
REMEMBERED = ("name", "model", "ams", "serial")  # of one that was removed. Never its code or certificate.

LOCK = threading.RLock()  # for writing the file, which setup and every follower do


class PrinterFile:
    """data/printer.json. It holds access codes, so only what setup and state.py pick out may be shown."""

    def __init__(self, folder):
        self.path = folder / "printer.json"

    def read(self):
        try:
            saved = read_json(self.path)
        except ValueError:  # edited by hand
            saved = None
        return saved if isinstance(saved, dict) else {}

    def all(self):
        """Every printer that was picked, in the order they were added. Each has an `id` and a `name`."""
        saved = self.read()
        first = {key: value for key, value in saved.items() if key not in SHARED}
        found = [first | {"id": FIRST_ID}] if first.get("model") or first.get("ip") else []
        found += [entry for entry in saved.get("more") or [] if isinstance(entry, dict) and entry.get("id")]
        return [entry | {"name": entry.get("name") or entry.get("model") or "Printer"} for entry in found]

    def get(self, printer):
        """What's saved of one, or {}."""
        return next((entry for entry in self.all() if entry["id"] == printer), {})

    def change(self, printer, edit):
        """`edit(entry)` returns what to save for a printer, given what's there now. Adds it if it's new."""
        with LOCK:
            saved = load_json(self.path, dict)
            if printer == FIRST_ID:  # its id isn't in the file, and it has a name only if it was given one
                shared = {key: saved[key] for key in SHARED if key in saved}
                own = {key: value for key, value in saved.items() if key not in SHARED}
                saved = edit(own) | shared
            else:
                more = saved.setdefault("more", [])
                at = next((i for i, entry in enumerate(more) if entry.get("id") == printer), None)
                edited = edit(dict(more[at]) if at is not None else {})
                if at is None and not edited:
                    return  # it was removed while its follower had something to save
                more[len(more) if at is None else at : len(more) if at is None else at + 1] = [{"id": printer} | edited]
            write_json(self.path, saved, 0o600)

    def removed(self):
        """What's remembered of the printers that were removed, the latest last, so one that's added again is the same."""
        gone = self.read().get("removed")
        return [entry for entry in gone if isinstance(entry, dict) and entry.get("id")] if isinstance(gone, list) else []

    def remove(self, printer):
        """Forgets how to reach a printer, and remembers which one it was."""
        with LOCK:
            saved = load_json(self.path, dict)
            if printer == FIRST_ID:
                entry = {key: value for key, value in saved.items() if key not in SHARED}
                saved = {key: saved[key] for key in SHARED if key in saved}
            else:
                entry = next((e for e in saved.get("more") or [] if e.get("id") == printer), {})
                saved["more"] = [e for e in saved.get("more") or [] if e.get("id") != printer]
            kept = {key: entry[key] for key in REMEMBERED if entry.get(key)}
            if serial := entry.get("serial") or entry.get("known"):
                kept["serial"] = serial
            others = [e for e in self.removed() if e["id"] != printer and (not serial or e.get("serial") != serial)]
            write_json(self.path, saved | {"removed": [*others, {"id": printer} | kept]}, 0o600)

    def bring_back(self, printer):
        """
        Lists a removed printer again, not connected. `known` is the serial number it had, by which setup tells whether
        it's really that one.
        """
        with LOCK:
            entry = next(e for e in self.removed() if e["id"] == printer)
            taken = {p["name"].lower() for p in self.all()}
            back = {key: entry[key] for key in ("name", "model", "ams") if entry.get(key)}
            if back.get("name", "").lower() in taken:
                del back["name"]
            if "name" not in back and (name := self.name_for(printer, back.get("model", ""))):
                back["name"] = name
            if entry.get("serial"):
                back["known"] = entry["serial"]
            self.change(printer, lambda _: back)
            saved = load_json(self.path, dict)
            saved["removed"] = [e for e in self.removed() if e["id"] != printer]
            if not saved["removed"]:
                del saved["removed"]
            write_json(self.path, saved, 0o600)

    def name_for(self, printer, model):
        """What to call a printer that wasn't given a name, or "" if its model says enough."""
        taken = {entry["name"] for entry in self.all() if entry["id"] != printer}
        if model not in taken:
            return ""
        return next(name for n in range(2, len(taken) + 3) if (name := f"{model} {n}") not in taken)


def maker(printers, print_):
    """
    The id of the one of `printers` that made a print. A print is only ever its own model's: if the printer it was
    logged for is another now, or it was logged before there could be several, it's the first one of that model. One that
    a removed printer made is no other's.
    """
    logged, model = print_.get("printer") or FIRST_ID, print_.get("model") or FIRST
    at = next((p for p in printers if p["id"] == logged), None)
    if not at or at.get("model") == model:
        return logged
    return next((p["id"] for p in printers if p.get("model") == model), logged)


class Printers:
    """What follows each printer. `follow(id)` makes a follower, a thread that hasn't started."""

    def __init__(self, folder, follow):
        self.file, self.make = PrinterFile(folder), follow
        self.lock, self.followers = threading.RLock(), {}

    def saved(self, printer):
        """Setup changed a printer, added it or removed it."""
        self.refresh()
        with self.lock:
            if printer in self.followers:
                self.followers[printer].wake()

    def refresh(self):
        """Starts following printers that were added, and stops with those that are gone."""
        with self.lock:
            listed = [entry["id"] for entry in self.file.all()]
            for printer in listed:
                self.of(printer)
            for printer in self.followers.keys() - set(listed):
                self.followers.pop(printer).stop()

    def of(self, printer):
        with self.lock:
            if printer not in self.followers:
                self.followers[printer] = self.make(printer)
                self.followers[printer].start()
            return self.followers[printer]

    def trays(self, printer):
        """{slot: what's in it} of one printer, for printer.parse_tray()'s fields."""
        follower = self.followers.get(printer)
        return follower.trays() if follower else {}

    def seed(self, printer, model, serial, status):
        self.of(printer).seed(model, serial, status)

    def listed(self):
        """[(what's saved of it, its follower)], leaving out any that were only just added or removed."""
        return [(entry, self.of(entry["id"])) for entry in self.file.all()]

