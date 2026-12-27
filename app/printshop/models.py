"""
What differs between printer models. web/src/lib/models.ts holds what only the page shows, under the same ids.

A model is added by describing it here and there. Nothing should take "not this model" to mean another one.
"""

from typing import NamedTuple

# Bambu ties the P2S axes to how much it prints: (hours a day at least, months between) for each
P2S_AXES = {"xy": ((5, 1), (1, 2), (0, 3)), "z": ((5, 3), (1, 4), (0, 5))}

# Each comes round after a number of `prints` or `days`, or by the axes above. `must` is what Bambu requires,
# and `uses` finds the spares it takes among the accessories.
P2S_TASKS = [
    {
        "id": "xy",
        "name": "Oil the X and Y rods",
        "must": True,
        "uses": "oil",
        "how": "Wipe the rods with a lint-free cloth, put on a little lubricant oil, then move the print head "
        "around by hand to spread it. Printer off and cool.",
    },
    {
        "id": "z",
        "name": "Grease the Z screws",
        "must": True,
        "uses": "grease",
        "how": "Wipe the old grease and dust off the three lead screws, put on a thin layer of lubricant grease, "
        "and oil the smooth rods beside them. Then run the bed up and down a few times.",
    },
    {
        "id": "plate",
        "name": "Wash the build plate",
        "prints": 10,
        "how": "Warm water and dish soap once it's cool, then don't touch the surface. "
        "Worth doing sooner if prints stop sticking.",
    },
    {
        "id": "tip",
        "name": "Check nozzle and sock",
        "days": 30,
        "uses": "sock|wip",
        "how": "Look for burnt plastic on the nozzle, tears in the silicone sock, and a worn or clogged wiper. "
        "Check the filament cutter while you're there.",
    },
    {
        "id": "dust",
        "name": "Clear scraps, wipe fans",
        "days": 30,
        "how": "Empty the purge chute, pick stray filament out of the chamber, and wipe the fans and vents.",
    },
    {
        "id": "tubes",
        "name": "Check AMS tubes",
        "days": 60,
        "uses": "ptfe|tube",
        "how": "Look for grooves, kinks or anything that drags. Bambu suggests new tubes about every two months "
        "in normal use, sooner with carbon fiber or other abrasive filament.",
    },
    {
        "id": "dry",
        "name": "Check AMS desiccant",
        "days": 30,
        "uses": "desiccant",
        "how": "Orange beads are dry. Once most are dark purple, dry them at 80 to 90 °C (never above 100 °C) "
        "or swap them.",
    },
]


class Model(NamedTuple):
    serial: str  # what its serial numbers start with
    offered: bool  # whether setup lets it be picked yet
    readings: tuple  # which of the printer's live readings mean something
    report_every: int  # seconds to leave between requests for a full status, or 0 for no limit
    partial: bool  # after the full status, it only reports what changed
    tasks: list  # the upkeep jobs
    axes: dict  # how often, for the jobs that go by hours of printing a day


MODELS = {
    "P2S": Model("22E", True, ("nozzle", "bed", "chamber", "wifi"), 0, False, P2S_TASKS, P2S_AXES),
    # Its jobs go in once they've been checked against Bambu's. It isn't offered until then.
    "P1S": Model("01P", False, ("nozzle", "bed", "wifi"), 300, True, [], {}),
}

# Other printers' serial numbers start like this. From community lists, not from Bambu.
UNSUPPORTED = ("00M", "01S", "030", "039", "094")

# What was saved before there was more than one model is about this one
FIRST = "P2S"


def model_of_serial(serial):
    """Which model a serial number is: its id, None for a printer that isn't supported, or "" if it can't be told."""
    start = str(serial or "").strip().upper()[:3]
    if start in UNSUPPORTED:
        return None
    return next((name for name, model in MODELS.items() if model.serial == start), "")


def is_offered(name):
    return name in MODELS and MODELS[name].offered
