"""
What differs between printer models. web/src/lib/models.ts holds what only the page shows, under the same ids.

A model is added by describing it here and there. Nothing should take "not this model" to mean another one.
"""

from typing import NamedTuple


class Model(NamedTuple):
    serial: str  # what its serial numbers start with
    offered: bool  # whether setup lets it be picked yet
    readings: tuple  # which of the printer's live readings mean something
    report_every: int  # seconds to leave between requests for a full status, or 0 for no limit
    partial: bool  # after the full status, it only reports what changed


MODELS = {
    "P2S": Model("22E", True, ("nozzle", "bed", "chamber", "wifi"), 0, False),
    "P1S": Model("01P", False, ("nozzle", "bed", "wifi"), 300, True),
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
