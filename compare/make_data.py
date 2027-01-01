#!/usr/bin/env python3
"""
Makes compare/data: what earlier releases leave behind. It runs those releases on made-up things, so the files are in the
shape they really wrote. Needs Docker and the releases' tags. What's in compare/data is kept, so this is only for changing it.
"""

import io
import json
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
import zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from container import ROOT, go_inside, is_inside

RELEASES = ("1.0.0", "1.3.0", "1.6.1")
UNPACKED = ROOT / "compare/releases.tmp"
PNG = b"\x89PNG\r\n\x1a\n" + bytes(60)
P2S = {"ip": "192.168.1.20", "serial": "MADEUP0000000P2S", "code": "11111111"}
H3C = {"ip": "192.168.1.21", "serial": "MADEUP0000000H3C", "code": "22222222"}
STL = b"solid made-up\nendsolid made-up\n"


def unpack():
    shutil.rmtree(UNPACKED, ignore_errors=True)
    for release in RELEASES:
        packed = subprocess.run(["git", "archive", f"v{release}", "app"], cwd=ROOT, check=True, capture_output=True).stdout
        tarfile.open(fileobj=io.BytesIO(packed)).extractall(UNPACKED / release, filter="data")


def make_3mf():
    file = io.BytesIO()
    settings = {"filament_colour": ["#FF6A13"], "filament_settings_id": ["Bambu PLA Basic @BBL P2S"]}
    with zipfile.ZipFile(file, "w") as archive:
        archive.writestr("3D/3dmodel.model", '<model><metadata name="Title">Lamp</metadata></model>')
        archive.writestr("Metadata/project_settings.config", json.dumps(settings))
        archive.writestr("Metadata/plate_1.png", PNG)
    return file.getvalue()


def tray(number, color, remain):
    about = {"tray_type": "PLA", "tray_sub_brands": "PLA Basic", "tray_color": color, "tray_weight": "1000"}
    return about | {"id": str(number), "tray_uuid": f"{number + 1:032X}", "remain": remain, "tray_info_idx": "GFA00"}


def report(state, job, name):
    trays = [tray(0, "FF6A13FF", 80), tray(1, "FFFFFFFF", 35), {"id": "2"}, {"id": "3"}]
    ams = {"ams": [{"id": "0", "humidity": "4", "temp": "24.5", "tray": trays}], "tray_exist_bits": "3", "tray_now": "0"}
    about = {"gcode_state": state, "subtask_name": name, "subtask_id": job, "task_id": job, "mc_percent": 40}
    return about | {"mc_remaining_time": 12, "layer_num": 5, "total_layer_num": 60, "ams": ams, "nozzle_diameter": "0.4"}


class Maker:
    def __init__(self, server):
        self.server = server

    def post(self, path, /, **body):
        answer = self.server.ask("POST", {"post": path, "body": body}, "owner")
        if answer["status"] != 200:
            raise SystemExit(f"{path} {body}: {answer['status']} {answer['body']}")
        return answer["body"]

    def state(self):
        return self.server.request("GET", "/api/state", {"Host": "localhost"})["body"]

    def upload(self, project, name, contents):
        path = f"/api/project/upload?project={project}&name={name}"
        headers = {"Host": "localhost", "X-Printshop": "1"}
        answer = self.server.request("POST", path, headers, contents)
        if answer["status"] != 200:
            raise SystemExit(f"{path}: {answer['status']} {answer['body']}")


def live_in(maker):
    """What an owner does in every release."""
    post = maker.post
    jade = post("/api/spool", brand="Bambu Lab", line="PLA Matte", color="Jade", hex=["00AE42"], left=640, price=19.99)["id"]
    post("/api/spool", brand="Małe Filamenty", line="PETG", color="Żółty", hex=["FFD400"], state="sealed", note="Für später 🧵")
    post("/api/spool", brand="Bambu Lab", line="PLA Silk", color="Dawn", hex=["FF77AA", "7755FF"], state="ordered")
    gone = post("/api/spool", brand="Bambu Lab", line="ABS", color="Black", hex=["000000"], state="finished", left=0)["id"]
    post("/api/use", id=jade, grams=42.5)
    post("/api/delete", id=gone)
    post("/api/low", low=150)
    post("/api/part", kind="nozzle", name="Hotend 0.4 mm", size="0.4", material="Hardened steel", qty=2)
    post("/api/part", kind="other", name="Glue stick", qty=1, low=1, price=4.5)
    post("/api/part", kind="other", name="Drybox", state="wish")
    items = [{"line": "PLA Basic", "color": "Red", "qty": 2}, {"line": "Scraper", "color": "", "qty": 1, "part": True}]
    post("/api/order/add", state="ordered", orders=["MADEUP-1"], date="2026-11-02", items=items)
    task = maker.state()
    desk = task["printers"][0] if "printers" in task else task
    first = next(iter(desk.get("care", {}).get("tasks") or []), None)
    if first:
        post("/api/care", task=first["id"], date="2026-10-01")
    post("/api/settings", cost=True, kg_price=21.5)
    post("/api/project/new", name="Lamp")
    post("/api/project/new", name="Vogelhäuschen")
    maker.upload("Lamp", "lamp.3mf", make_3mf())
    maker.upload("Lamp", "shade.stl", STL)
    maker.upload("Lamp", "photo.png", PNG)
    post("/api/project/edit", project="Lamp", status="done", notes="Two walls")
    post("/api/project/file", path="Lamp/lamp.3mf", note="0.2 mm", result="good")
    post("/api/project/favorite", path="Lamp/lamp.3mf", on=True)
    post("/api/guest/new", name="Robin")


def print_something(server, ip):
    for job, name, last in (("1001", "Lamp", "FINISH"), ("1002", "Shade", "FAILED")):
        for state in ("RUNNING", last):
            server.printers[ip].say(report(state, job, name))
            time.sleep(1.2)


def wait_for_printer(server, ip):
    from servers import wait_until

    wait_until(lambda: server.printers[ip].listening, f"the printer at {ip} isn't listened to")


def make(name, release, work, case, certificates):
    from servers import Server, prepare_app

    app = Path(tempfile.mkdtemp())
    prepare_app(app, UNPACKED / release / "app")
    case = case | {"checks_updates": True}  # or it gets a file that older releases never wrote
    server = Server(["python", "-B", str(app / "server.py")], app, case, certificates)
    try:
        server.start()
        work(Maker(server))
        time.sleep(1.5)
        server.stop()
        keep(server, name)
    finally:
        server.close()


def keep(server, name):
    target = ROOT / "compare/data" / name
    shutil.rmtree(target, ignore_errors=True)
    target.mkdir(parents=True)
    times = {}
    for folder in ("data", "prints"):
        shutil.copytree(server.folder / folder, target / folder)
        for file in sorted((target / folder).rglob("*")):
            times[str(file.relative_to(target))] = round(file.stat().st_mtime, 3)
    auth = target / "data/auth.json"
    if auth.exists():  # the ones the comparison signs in are added again each time
        saved = json.loads(auth.read_text())
        saved["sessions"] = {}
        saved["guests"] = [guest for guest in saved.get("guests", []) if guest["id"] != "9e570001"]
        auth.write_text(json.dumps(saved, indent=1, ensure_ascii=False))
    (target / "times.json").write_text(json.dumps(times, indent=1, ensure_ascii=False) + "\n")
    print(f"{name:18} {len(times)} files and folders")


def main():
    if not is_inside():
        unpack()
    try:
        go_inside(server=False)
        make_all()
    finally:
        if not is_inside():
            shutil.rmtree(UNPACKED, ignore_errors=True)


def make_all():
    from servers import add_addresses, make_certificates

    add_addresses()
    certificates = make_certificates(Path(tempfile.mkdtemp()))
    one = {P2S["ip"]: {"code": P2S["code"], "status": report("IDLE", "0", "")}}
    two = one | {H3C["ip"]: {"code": H3C["code"], "status": report("IDLE", "0", "")}}

    def first_release(maker):
        wait_for_printer(maker.server, P2S["ip"])
        live_in(maker)
        print_something(maker.server, P2S["ip"])

    def with_setup(maker):
        maker.post("/api/setup/printer", model="P2S", **P2S)
        wait_for_printer(maker.server, P2S["ip"])
        live_in(maker)
        print_something(maker.server, P2S["ip"])

    def several(maker):
        with_setup(maker)
        maker.post("/api/setup/printer", printer="new", model="H3C", **H3C)
        maker.post("/api/setup/printer", printer="new", model="A1")

    made = (
        ("1.0.0", "1.0.0", first_release, {"files": {"data/printer.json": P2S}, "printers": one}),
        ("1.3.0", "1.3.0", with_setup, {"printers": one}),
        ("1.6.1", "1.6.1", with_setup, {"printers": one}),
        ("several-printers", "1.6.1", several, {"printers": two}),
    )
    with ThreadPoolExecutor() as pool:
        for one_of_them in [pool.submit(make, *about, certificates) for about in made]:
            one_of_them.result()


if __name__ == "__main__":
    main()
