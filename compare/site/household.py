"""
A made-up household for printshop-rust.local: two printers, spools, equipment and projects. Nothing in it is from a real one.

    python household.py <folder>           makes data/ and prints/ in there, if they aren't there yet
    python household.py <folder> reset     makes them as new
"""

import json
import os
import shutil
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "compare"))
DAY = 86_400

# Both are on this container's own loopback, which is all that the server can reach
P2S = {"model": "P2S", "ams": "AMS 2 Pro", "ip": "127.0.0.2", "serial": "MADEUP0000000P2S", "code": "11111111"}
H3C = {"id": "d821dc", "model": "H3C", "name": "Workshop", "ip": "127.0.0.3", "serial": "MADEUP0000000H3C", "code": "22222222"}

# material, color, grams left, state. Those with a tag are in a printer
SPOOLS = [
    ("PLA Basic", "Pink", 830, "open", "A1"),
    ("PLA Matte", "Lemon Yellow", 750, "open", "A2"),
    ("PETG HF", "Lake Blue", 590, "open", "A3"),
    ("PLA Silk", "Blue Hawaii", 340, "open", "A4"),
    ("PLA-CF", "Burgundy Red", 865, "open", "B1"),
    ("PLA Basic", "Sunflower Yellow", 720, "open", "C1"),
    ("PLA Basic", "Purple", 675, "open", "C2"),
    ("PLA Basic", "Black", 870, "open", "C3"),
    ("PLA Matte", "Grass Green", 120, "open", "C4"),
    ("PETG HF", "Forest Green", 760, "open", ""),
    ("PETG HF", "Cream", 885, "open", ""),
    ("PLA Glow", "Glow Green", 90, "open", ""),
    ("PLA Marble", "Red Granite", 780, "open", ""),
    ("PLA Matte", "Sakura Pink", 520, "open", ""),
    ("PLA Matte", "Marine Blue", 885, "open", ""),
    ("PLA Silk+", "Candy Green", 845, "open", ""),
    ("PLA Galaxy", "Nebulae", 810, "open", ""),
    ("PLA Wood", "Black Walnut", 900, "open", ""),
    ("PLA Basic", "Jade White", 1000, "sealed", ""),
    ("PLA Basic", "Cobalt Blue", 1000, "sealed", ""),
    ("PETG HF", "Lime Green", 1000, "sealed", ""),
    ("PLA Basic", "Turquoise", 1000, "ordered", ""),
    ("PLA Matte", "Plum", 1000, "ordered", ""),
    ("PLA Basic", "Red", 0, "finished", ""),
    ("PLA Matte", "Terracotta", 0, "finished", ""),
]
PARTS = [
    ("plate", "Textured PEI plate", {"surface": "textured", "on": True}),
    ("plate", "Smooth PEI plate", {"surface": "smooth"}),
    ("nozzle", "Hotend", {"size": "0.4", "material": "Hardened steel", "on": True}),
    ("nozzle", "Hotend", {"size": "0.2", "material": "Stainless steel"}),
    ("care", "Silicone sock", {"qty": 3, "low": 1, "fits": "P2S"}),
    ("care", "Lubricant grease", {}),
    ("care", "Glue stick", {"qty": 0}),
]


def tag_of(place):
    """The tag of the spool in a place, such as "A1"."""
    return place.encode().hex().upper().rjust(32, "0")


def filament(line, color):
    return next(one for one in CATALOG if (one["line"], one["name"]) == (line, color))


CATALOG = json.loads((ROOT / "server/rules/src/catalog.json").read_text())


def make_spool(number, line, color, left, state, place):
    official, today = filament(line, color), date(0)
    return {
        "id": f"{number + 1:08x}", "brand": "Bambu Lab", "line": line, "type": line.split(" ")[0], "color": color,
        "hex": official["hex"], "clear": official["clear"], "total": 1000, "left": left, "tare": None, "state": state,
        "place": "" if place else "Shelf", "price": 22.99, "link": "", "opened": date(12) if state in ("open", "finished") else "",
        "dried": date(5) if line.startswith("PETG") and state == "open" else "", "note": "On its way." if state == "ordered" else "",
        "rfid": tag_of(place) if place else "", "cloud_id": None, "in_bambu": False, "weighed": "",
        "seen": {"printer": left} if place else {}, "added": today, "finished": date(2) if state == "finished" else "", "empty": "",
    } | ({"seen_in": H3C["id"]} if place.startswith("C") else {})  # fmt: skip


def make_part(number, kind, name, fields):
    part = {"id": f"{number + 1:08x}", "kind": kind, "name": name, "detail": "", "size": "", "material": "", "surface": ""}
    part |= {"finish": "", "qty": 1, "low": None, "state": "here", "on": False, "place": "", "link": "", "price": None, "note": ""}
    return part | fields


def date(days_ago):
    return time.strftime("%Y-%m-%d", time.localtime(time.time() - days_ago * DAY))


def make(folder, is_reset=False):
    data, prints = folder / "data", folder / "prints"
    if is_reset:
        for old in (data, prints):
            shutil.rmtree(old, ignore_errors=True)
    if not data.exists():
        unfinished = folder / "data.new"
        shutil.rmtree(unfinished, ignore_errors=True)
        unfinished.mkdir(parents=True)
        spools = [make_spool(number, *spool) for number, spool in enumerate(SPOOLS)]
        parts = [make_part(number, *part) for number, part in enumerate(PARTS)]
        library = {"version": 2, "low": 200, "slots": {}, "spools": spools, "parts": parts, "orders": {}}
        for name, contents in (
            ("library", library),
            ("printer", P2S | {"more": [H3C]}),
            ("settings", {"cost": True, "kg_price": 22.99, "edge_g": 30, "hide_usage": False}),
        ):
            file = unfinished / f"{name}.json"
            file.write_text(json.dumps(contents, ensure_ascii=False, indent=1))
            file.chmod(0o600 if name == "printer" else 0o644)
        unfinished.rename(data)
    if not prints.exists():
        shutil.copytree(ROOT / "web/demo/public/file", prints)  # the demo's projects, which are made up too


if __name__ == "__main__":
    os.umask(0o022)
    make(Path(sys.argv[1]), is_reset=sys.argv[2:] == ["reset"])
