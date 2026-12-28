"""What the tests share. Importing it makes the server's modules importable."""

import io
import json
import os
import shutil
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent
PUBLIC = "shop.example.test"
LONG_AGO = 1_750_000_000

sys.path.insert(0, str(ROOT / "app"))
sys.dont_write_bytecode = True
os.environ["PUBLIC_HOST"] = PUBLIC

PNG = b"\x89PNG\r\n\x1a\n" + bytes(1000)
JPEG = b"\xff\xd8\xff" + bytes(500)


class TestInFolder(unittest.TestCase):
    """Gives every test an empty folder of its own."""

    def setUp(self):
        self.folder = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.folder)

    def offer(self, *names):
        """Has setup take these printers for one test, whether or not they're ready."""
        from printshop import models

        ready = {name: models.MODELS[name]._replace(offered=True) for name in names}
        patch = mock.patch.dict(models.MODELS, ready)
        patch.start()
        self.addCleanup(patch.stop)


def write_file(path, contents=b"solid", age=0):
    """A file that was last changed a while ago, so it counts as fully saved."""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(contents)
    os.utime(path, (LONG_AGO - age, LONG_AGO - age))


def make_3mf(settings=None, shape="a", picture=PNG):
    """A 3MF the way Bambu Studio writes them, with one object printed in the first of two filaments."""
    settings = {
        "filament_colour": ["#FF0000FF", "#00FF0080"],
        "filament_settings_id": ["Bambu PLA Basic @BBL P2S", "Bambu PETG Basic (0.4)"],
    } | (settings or {})
    objects = (
        '<config><object id="1"><metadata key="name" value="ears.stl"/><metadata key="extruder" value="1"/>'
        "</object><plate/></config>"
    )
    file = io.BytesIO()
    with zipfile.ZipFile(file, "w") as archive:
        archive.writestr("3D/3dmodel.model", '<model><metadata name="Title">Puppy &amp;amp; co</metadata></model>')
        archive.writestr("3D/Objects/object_1.model", f"<triangles>{shape}</triangles>")
        archive.writestr("Metadata/project_settings.config", json.dumps(settings))
        archive.writestr("Metadata/model_settings.config", objects)
        if picture:
            archive.writestr("Metadata/plate_1.png", picture)
    return file.getvalue()


# ── made-up reports from a printer with a rack of tools ──
# In the shapes in specs/008-h3c-p3c-support/research.md. Nothing in them is from a real printer.

# Its own AMS's unit number, type, slots, and first bit in `tray_exist_bits`
RACKS = {"H3C": (32, 6, 9, 28), "P3C": (33, 7, 7, 37)}
NOTHING_HELD = 0xFFFF


def held(unit, tray=0):
    """How a report says which slot something is fed from. Units 247 to 255 are filament from outside."""
    return unit << 8 | tray


def tray_with(number, **changes):
    return {
        "id": str(number),
        "state": 283,
        "tray_type": "PLA",
        "tray_sub_brands": "PLA Basic",
        "tray_color": f"0000{number:02X}FF",
        "tray_uuid": f"{number + 1:032X}",
        "tray_weight": "1000",
        "remain": 50,
    } | changes


def rack_ams(model, loaded=(1, 2), zones=None, unit=None):
    """The AMS that's part of the printer, with spools in the slots numbered in `loaded`."""
    number, kind, count, _ = RACKS[model]
    if zones is None:
        dries = [5, 7] if model == "H3C" else []
        zones = [zone for zone in (dries, [n for n in range(count) if n not in dries]) if zone]
    return {
        "id": str(number if unit is None else unit),
        "info": f"24000200{kind}",
        # `dry_time` isn't 0 with nothing drying, as in a real report
        "zone_info": [
            {"zone_id": i, "zone_slots": slots, "humidity_raw": str(27 + i), "temp": f"{20 + i}.5", "dry_time": 8}
            | {"info": f"24000200{kind}"}
            for i, slots in enumerate(zones)
        ],
        "tray": [tray_with(n) if n + 1 in loaded else {"id": str(n), "state": 160} for n in range(count)],
    }


def outside_filament(tool, kind="TPU"):
    """Filament that reaches a tool without an AMS. It counts down from 255, which is tool 1."""
    return {"id": str(256 - tool), "state": 257, "tray_type": kind, "tray_color": "FF0000FF", "tray_diameter": "2.85"}


def rack_tools(model, mounted=None, fitted=None, **changes):
    """
    `mounted` is the number of the tool on the head, `fitted` those there are, and `changes` go to one tool: t3={…}.
    """
    unit, _, count, _ = RACKS[model]
    fitted = range(1, count + 1) if fitted is None else fitted
    tools, there = [], 0
    for tool in fitted:
        at = 0 if tool == mounted else 15 + tool
        there |= 1 << at
        known = {"addr_id": tool - 1, "id": at, "diameter": 0.4, "type": "HS01", "sn": f"TOOL{tool}"}
        known |= {"temp": 220 << 16 | 220 if tool == mounted else 40 + tool, "p_t": tool * 3600}
        tools.append(known | {"snow": held(unit, tool - 1)} | changes.get(f"t{tool}", {}))
    return {"exist": there, "info": tools, "src_id": 255, "tar_id": 255}


def rack_report(model="H3C", tool=None, slot=None, tray_now=None, loaded=(1, 2), external=(), outside=(), **tools):
    """
    A whole report. Idle without a `tool`, or else printing with it from `slot`, as `held` gives it, which is its own
    slot in the built-in AMS unless said. `external` holds other AMS units.
    """
    unit, _, _, first_bit = RACKS[model]
    if tool and slot is None:
        slot = held(unit, tool - 1)
    if tray_now is None:
        tray_now = slot & 0xFF if tool else 255
    bits = sum(1 << first_bit + number - 1 for number in loaded)
    for other in external:
        at = int(other["id"])
        start = at * 4 if at < 4 else 16 + at - 128
        bits |= sum(1 << start + int(tray["id"]) for tray in other["tray"] if "tray_type" in tray)
    nozzle = rack_tools(model, tool, **tools)
    if tool:
        nozzle |= {"src_id": 15 + tool, "tar_id": 15 + tool}
    return {
        "gcode_state": "RUNNING" if tool else "FINISH",
        "subtask_name": "Whistle",
        "subtask_id": "77",
        "nozzle_temper": 41,  # a parked tool's
        "ams": {
            "ams": [*external, rack_ams(model, loaded)],
            "tray_exist_bits": f"{bits:x}",
            "tray_now": str(tray_now),
        },
        "vir_slot": list(outside),
        "device": {"nozzle": nozzle, "extruder": {"info": [{"id": 0, "snow": slot if tool else NOTHING_HELD}]}},
    }


def tool_change(model="H3C", before=1, after=3, **more):
    """The reports of one tool change, first to last. The next slot is named before anything has moved."""
    unit = RACKS[model][0]
    coming = held(unit, after - 1)

    def under_way(report, tool, slot, tray_now):
        report["gcode_state"] = "RUNNING"
        report["device"]["extruder"]["info"][0]["snow"] = slot
        report["ams"]["tray_now"] = str(tray_now)
        report["device"]["nozzle"] |= {"src_id": 15 + after, "tar_id": 15 + tool}
        return report

    return [
        rack_report(model, before, **more),
        under_way(rack_report(model, before, **more), before, coming, before - 1),
        under_way(rack_report(model, **more), before, coming, 255),
        under_way(rack_report(model, after, **more), after, coming, 255),
        rack_report(model, after, **more),
    ]
