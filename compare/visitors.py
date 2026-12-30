#!/usr/bin/env python3
"""
Asks the new server for everything on the list of what it answers, as each kind of visitor, and says where somebody gets
more or less than the list says. Then it looks for marked secrets in all that a guest and a stranger got. Needs only Docker.
"""

import json
import re
import sys
import tempfile
import time
from pathlib import Path

from container import ROOT, go_inside

LIST = ROOT / "specs/016-rust-server/contracts/http-routes.md"
DATA = ROOT / "compare/data/several-printers"
P2S = "192.168.1.20"
STL = "solid {}\nendsolid\n"

# What nobody gets, the owner's page included, and what may not be in the log either
FOR_NOBODY = {
    "the P2S's access code": "MARKCOD1",
    "the H3C's access code": "MARKCOD2",
    "the token of the Bambu account": "marked-bambu-token",
    "a guest link's fingerprint": "ma4ced0fee",
    "a passkey": "marked-passkey",
    "an owner's session": "made-up-owner-token",
    "a guest's session": "made-up-guest-token",
    "an order's number": "MARKED-ORDER",
}
# What's on the owner's page and nobody else's
FOR_THE_OWNER = {
    "a serial number": "MADEUP0000000P2S",
    "a printer's address": P2S,
    "a spool's price": "4321.57",
    "a spool's note": "marked note of a spool",
    "a spool's link": "https://example.test/marked-spool",
    "a part's price": "5432.68",
    "a part's note": "marked note of a part",
    "a part's link": "https://example.test/marked-part",
    "the price of a kilo": "3210.46",
    "a guest's name": "Marked Guest",
    "a secret project": "Marked Secret",
    "a file in a secret project": "marked-plan",
    "what's in a secret file": "solid marked-inside",
    "a print of a secret project": "Marked Print",
    "a project whose settings can't be read": "Marked Typo",
    "a file that was removed": "marked-removed",
    "the folder it's installed in": "/Users/marked/printshop",
}
VISITORS = ("owner", "owner away", "guest", "stranger")


def read_list():
    """[(method, path, who)] as it says in http-routes.md."""
    found = []
    for section in LIST.read_text().split("\n## ")[1:]:
        method = {"Looking": "GET", "Changing": "POST"}.get(section.partition(":")[0])
        for row, who in re.findall(r"^\| (.*?`.*?) \| (\w+)", section, re.MULTILINE) if method else ():
            before = "/"
            for name in re.findall(r"`([^`]+)`", row):
                before = name if name.startswith("/") else before.rpartition("/")[0] + "/" + name
                found.append((method, before, who))
    return found


# ── a household with secrets ──


def report(name, job, state):
    tray = {"id": "0", "tray_type": "PLA", "tray_sub_brands": "PLA Basic", "tray_color": "FF6A13FF", "tray_weight": "1000"}
    tray |= {"tray_uuid": "00000000000000000000000000000001", "remain": 80, "tray_info_idx": "GFA00"}
    ams = {"ams": [{"id": "0", "humidity": "4", "temp": "24.5", "tray": [tray]}], "tray_exist_bits": "1", "tray_now": "0"}
    about = {"gcode_state": state, "subtask_name": name, "subtask_id": job, "task_id": job, "mc_percent": 40, "ams": ams}
    return about | {"mc_remaining_time": 12, "layer_num": 5, "total_layer_num": 60, "nozzle_diameter": "0.4"}


def household():
    """The made-up data of a release, with something marked wherever there's a secret."""
    read = lambda name: json.loads((DATA / "data" / name).read_text())  # noqa: E731
    library, printers, prints, saves = (read(f"{name}.json") for name in ("library", "printer", "prints", "saves"))
    library["spools"][0] |= {"price": 4321.57, "note": "marked note of a spool", "link": "https://example.test/marked-spool"}
    library["parts"][0] |= {"price": 5432.68, "note": "marked note of a part", "link": "https://example.test/marked-part"}
    library["orders"]["MARKED-ORDER"] = library["orders"]["MADEUP-1"]
    printers["code"], printers["more"][0]["code"] = "MARKCOD1", "MARKCOD2"
    prints.append(prints[0] | {"id": "5ec4e701", "name": "Marked Print", "job": "3001", "started": prints[0]["ended"] - 9000})
    saves["files"]["Lamp/marked-removed.stl"] = saves["files"]["Lamp/shade.stl"]
    guest = {"id": "9e570002", "name": "Marked Guest", "hash": "ma4ced0fee" * 6, "made": 1_750_000_000, "seen": None}
    key = {"id": "marked-passkey", "public": "marked-passkey", "count": 0, "added": "2026-12-30"}
    files = {
        "data/library.json": library,
        "data/printer.json": printers,
        "data/prints.json": prints,
        "data/saves.json": saves,
        "data/auth.json": {"keys": [key], "sessions": {}, "guests": [guest]},
        "data/bambu.json": {"token": "marked-bambu-token", "saved": "2026-11-01"},
        "data/settings.json": read("settings.json") | {"kg_price": 3210.46},
        "prints/Marked Secret/marked-plan.stl": STL.format("marked-inside"),
        "prints/Marked Secret/photo.png": "\x89PNG solid marked-inside",
        "prints/Marked Secret/project.json": {"secret": True},
        "prints/Marked Typo/thing.stl": STL.format("marked-inside too"),
        "prints/Marked Typo/project.json": "{ typo",
        "prints/loose.stl": STL.format("loose"),
    }
    return {
        "name": "visitors",
        "data": "several-printers",
        "files": files,
        "printers": {P2S: {"status": report("", "0", "IDLE")}},
        "environment": {"INSTALL_DIR": "/Users/marked/printshop"},
    }


# ── asking ──


class Asking:
    """Notes everything that each visitor gets."""

    def __init__(self, server):
        self.server, self.got, self.problems = server, {visitor: [] for visitor in VISITORS}, []

    def ask(self, method, path, visitor, body=None):
        answer = self.server.ask(method, {method.lower(): path, "body": body or {}}, visitor)
        self.got[visitor].append((f"{method} {path}", json.dumps([answer["headers"], answer["body"]], ensure_ascii=False)))
        return answer

    def wrong(self, what):
        self.problems.append(what)


def files_in(view):
    """Every address of a file that a view of the projects leads to, by the kind of address. Removed ones too."""
    found = {"/file/": set(), "/save/": set(), "/thumb/": set(), "/photo/": set()}

    def look(value):
        if isinstance(value, list):
            for item in value:
                look(item)
        elif isinstance(value, dict):
            if isinstance(value.get("path"), str) and value["path"]:
                found["/file/"].add(value["path"])
            for sha in (value.get("sha"), value.get("key")):
                if isinstance(sha, str) and re.fullmatch("[0-9a-f]{32}", sha):
                    found["/save/"].add(f"{sha}/a.stl")
                    found["/thumb/"].add(sha)
                    found["/photo/"].add(sha)
            for item in value.values():
                look(item)

    look(view)
    return {start + path.replace(" ", "%20") for start, paths in found.items() for path in paths}


def expected(who, visitor, path, status):
    """Whether that's what the list says, as far as the status tells."""
    if path.startswith("/api/auth/") and visitor == "owner":
        return status == 403  # only at the public address
    if visitor == "stranger" and who != "anyone":
        return status == 401
    if visitor == "guest" and who == "owner":
        return status == 403
    if visitor == "stranger" and path in ("/https", "/printshop-local.crt"):
        return status == 401  # not with a public address, and a stranger isn't told so
    return status not in (401, 403) and status < 500


def example(path, link):
    """An address for a path with something left open."""
    return {
        "/get/<token>/<name>": link,
        "/assets/<name>": "/assets/index-abc.js",
        "/file/<path>": "/file/Lamp/shade.stl",
        "/save/<sha>/<name>": "/save/310a3ff6bcc85fb3a0234239c87af75a/shade.stl",
        "/thumb/<sha>": "/thumb/9b31ced709dedbd7be9c12f2c02f08b6",
        "/photo/<key>": "/photo/9b31ced709dedbd7be9c12f2c02f08b6",
    }.get(path, path)


def ask_for_everything(asking, link):
    """Guests and strangers first. Whatever they ask for, nothing changes."""
    listed = sorted(read_list(), key=lambda route: route[1] == "/api/auth/out")  # that one ends a session
    before = asking.server.files()
    for visitor in reversed(VISITORS):
        # What isn't on the list isn't there, and a stranger isn't even told that
        for method, path in (("GET", "/api/made-up"), ("POST", "/api/made-up")):
            status, right = asking.ask(method, path, visitor)["status"], {"stranger": (401,), "guest": (403, 404)}.get(visitor, (404,))
            if status not in right:
                asking.wrong(f"{method} {path} isn't on the list, and {visitor} got {status}")
        for method, path, who in listed:
            if path == "/api/auth/out" and visitor == "guest" and (changed := changes(before, asking.server.files())):
                asking.wrong(f"a guest or a stranger changed {', '.join(changed)}")
            for method in (method, "HEAD") if method == "GET" else (method,):
                status = asking.ask(method, example(path, link), visitor)["status"]
                if not expected(who, visitor, path, status):
                    asking.wrong(f"{method} {path} is for {who}, and {visitor} got {status}")


def changes(before, after):
    return sorted(name for name in before.keys() | after.keys() if before.get(name) != after.get(name))


def ask_for_files(asking):
    """Every file that the owner can get. A guest gets those on their own page, and a stranger none."""
    views = {visitor: asking.ask("GET", "/api/projects", visitor)["body"] for visitor in ("owner", "guest")}
    theirs, all_of_them = files_in(views["guest"]), files_in(views["owner"])
    if not theirs or not theirs < all_of_them:
        asking.wrong("a guest should see some of the files, and the owner more")
    for path in sorted(all_of_them):
        owner, guest, stranger = (asking.ask("GET", path, visitor)["status"] for visitor in ("owner", "guest", "stranger"))
        if stranger != 401 or guest != (owner if path in theirs else 404):
            asking.wrong(f"{path}: the owner got {owner}, a guest {guest} and a stranger {stranger}")


def look_for_secrets(asking, log):
    def places(visitor, mark):
        return [what for what, said in asking.got[visitor] if mark in said or mark in what]

    for what, mark in FOR_NOBODY.items():
        for visitor in VISITORS:
            if found := places(visitor, mark):
                asking.wrong(f"{visitor} got {what}, from {found[0]}")
        if mark in log:
            asking.wrong(f"the log has {what}")
    for what, mark in FOR_THE_OWNER.items():
        if not places("owner", mark):
            asking.wrong(f"not even the owner got {what}, so this looks for the wrong thing")
        for visitor in ("guest", "stranger"):
            found = [(place, said) for place, said in asking.got[visitor] if mark in said]
            if found:
                asking.wrong(f"{visitor} got {what}, from {found[0][0]}")


def check(program, app):
    """What's wrong with a server, or nothing. `program` starts it, and `app` has its page."""
    from servers import Server, make_certificates, wait_until

    server = Server(program, app, household(), make_certificates(Path(tempfile.mkdtemp())))
    asking = Asking(server)
    try:
        server.start()
        server.settle()
        wait_until(lambda: server.request("GET", "/api/projects", {"Host": "localhost"})["body"].get("ready"), "the projects aren't read")
        server.say(P2S, report("Marked Print", "3002", "RUNNING"))
        server.wait_until_quiet()
        link = asking.ask("POST", "/api/project/link", "owner", {"path": "loose.stl"})["body"]["url"]
        asking.ask("POST", "/api/project/file", "owner", {"path": "Lamp/shade.stl", "note": "a"})
        ask_for_files(asking)
        ask_for_everything(asking, link)
        look_for_secrets(asking, (server.folder / "log").read_text())
    finally:
        server.close()
    return asking.problems, {visitor: len(got) for visitor, got in asking.got.items()}


def main():
    go_inside()
    from servers import add_addresses, prepare_app

    add_addresses()
    app = Path(tempfile.mkdtemp())
    prepare_app(app)
    begun = time.time()
    problems, asked = check(["printshop", "serve"], app)
    print(f"{len(read_list())} routes, {len(FOR_NOBODY) + len(FOR_THE_OWNER)} secrets, {time.time() - begun:.0f} s")
    print("asked " + ", ".join(f"{count} times as {visitor}" for visitor, count in asked.items()))
    for problem in problems:
        print(f"✗ {problem}")
    sys.exit(1 if problems else 0)


if __name__ == "__main__":
    main()
