"""
What somebody does with printshop, and whether it's all still there.
  household.py add NAME        adds one of everything, called after NAME
  household.py look FILE       writes down what there is
  household.py same A B        fails unless everything in A is in B as well, and the same
  household.py install VERSION asks the page's way for an update
"""

import json
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

HERE = "http://127.0.0.1:8098"
SPOOL = ("brand", "line", "color", "hex", "left", "price", "note", "state", "place")
PART = ("kind", "name", "size", "qty", "low", "state", "price", "note")


def ask(path, body=None, raw=None):
    sent = raw if raw is not None else json.dumps(body).encode() if body is not None else None
    request = urllib.request.Request(HERE + path, sent, {"X-Printshop": "1", "Host": "localhost"})
    try:
        with urllib.request.urlopen(request, timeout=30) as answer:
            return json.load(answer)
    except urllib.error.HTTPError as error:
        sys.exit(f"{path}: {error.code} {error.read().decode()[:300]}")


def add(name):
    spool = ask("/api/spool", {"brand": "Bambu Lab", "line": "PLA Matte", "color": name, "hex": ["00AE42"], "left": 640, "price": 19.99, "note": "Für später 🧵"})["id"]
    ask("/api/use", {"id": spool, "grams": 12.5})
    ask("/api/part", {"kind": "nozzle", "name": f"Hotend {name}", "size": "0.4", "qty": 2, "price": 34.5})
    item = {"sku": "10101", "line": "PLA Basic", "color": f"Black {name}", "hex": ["#000000"], "clear": False, "qty": 2, "total": 1000, "refill": True, "check": ""}
    ask("/api/order/add", {"state": "ordered", "orders": [f"MADEUP-{name}"], "date": "2026-11-02", "items": [item]})
    ask("/api/settings", {"kg_price": 20 + len(name)})
    ask("/api/project/new", {"name": f"Kite {name}"})
    where = urllib.parse.urlencode({"project": f"Kite {name}", "name": "sail.stl"})
    ask(f"/api/project/upload?{where}", raw=f"solid {name}\nendsolid\n".encode())
    ask("/api/project/edit", {"project": f"Kite {name}", "status": "done", "notes": f"Two walls, {name}"})
    ask("/api/project/file", {"path": f"Kite {name}/sail.stl", "note": f"0.2 mm {name}", "result": "good"})
    ask("/api/guest/new", {"name": f"Robin {name}"})


def look():
    """{what: how it is} of everything the owner put in."""
    state, projects = ask("/api/state"), ask("/api/projects")
    found = {f"spool {spool['id']}": {field: spool.get(field) for field in SPOOL} for spool in state["spools"]}
    found |= {f"part {part['id']}": {field: part.get(field) for field in PART} for part in state["parts"]}
    for project in projects["projects"]:
        name = project.get("name") or project["id"]
        found[f"project {name}"] = [project["status"], project["notes"]]
        files = [*project["files"], *(file for piece in project.get("pieces", []) for file in piece.get("files", []))]
        found |= {f"file {file['path']}": [file["note"], file["result"], file["size"], len(file["saves"])] for file in files}
    found |= {f"guest {guest['name']}": True for guest in ask("/api/guests")}
    with open("data/prints.json") as file:
        found |= {f"print {print['id']}": [print["name"], print.get("result"), print.get("used")] for print in json.load(file)}
    with open("data/library.json") as file:
        found |= {f"order {number}": True for number in json.load(file).get("orders", {})}
    return found


def compare(before, after):
    before, after = (json.load(open(name)) for name in (before, after))
    kinds = {what.split()[0] for what in before}
    if missing := {"spool", "part", "project", "file", "guest", "print", "order"} - kinds:
        sys.exit(f"nothing to look for: {missing}")
    lost = [f"{what}: {was} became {after.get(what, 'nothing')}" for what, was in before.items() if after.get(what) != was]
    print(f"{len(before) - len(lost)} of {len(before)} things are as they were")
    sys.exit("\n".join(lost) if lost else 0)


command, *given = sys.argv[1:]
if command == "add":
    add(*given)
elif command == "look":
    found = None
    while found != (found := look()) or not ask("/api/projects").get("ready", True):  # it reads the projects after starting
        time.sleep(2)
    with open(given[0], "w") as file:
        json.dump(found, file, indent=1, ensure_ascii=False)
elif command == "same":
    compare(*given)
elif command == "install":
    ask("/api/updates/install", {"version": given[0]})
