"""
Which printers use an accessory, and how many of it. An accessory's `in_use` is {printer: how many}, beside `on`, which
is true when any printer uses it. One that's `on` without `in_use` is the first printer's, as before there could be
several.
"""

import re

from .printers import FIRST_ID


def ams_model(name):
    """Which AMS something is by its name: "" if the name doesn't say, None if it isn't one."""
    found = re.search(r"(?i)\bAMS\b(?:\s?(2\s?Pro|HT|lite)\b)?", name)
    if not found:
        return None
    if found[1]:
        return {"2": "AMS 2 Pro", "h": "AMS HT", "l": "AMS lite"}[found[1][0].lower()]
    return "AMS" if re.fullmatch(r"(?i)\s*(?:bambu(?:\s+lab)?\s+)?AMS\s*", name) else ""


def is_ams(part):
    return part["kind"] == "gear" and ams_model(part["name"]) is not None


def uses(part):
    """{printer: how many}. Without `in_use`, all of an AMS is set up, and one of anything else."""
    if not part["on"]:
        return {}
    return dict(part.get("in_use") or {FIRST_ID: max(1, part["qty"]) if is_ams(part) else 1})


def used(part, printer):
    return uses(part).get(printer, 0)


def free(part):
    """How many no printer uses."""
    return max(0, part["qty"] - sum(uses(part).values()))


def save_uses(part, counts):
    """`in_use` is left out where it says nothing new, so with one printer the file stays as it was."""
    counts = {printer: count for printer, count in counts.items() if count > 0}
    part["on"] = bool(counts)
    part.pop("in_use", None)
    # Two hotends in a printer with two nozzles aren't written down for the first: see Accessories.count_hotends()
    if counts and counts != uses(part) and not (part["kind"] == "nozzle" and set(counts) == {FIRST_ID}):
        part["in_use"] = counts


def put_on(part, printer, count=None):
    """
    Has a printer use `count`, or one, or every AMS there is if no other printer has any. What there isn't enough of
    comes off the others. -> the part
    """
    counts = uses(part)
    others = sum(counts.values()) - counts.pop(printer, 0)
    if count is None:
        count = part["qty"] if is_ams(part) and not others else 1
    count = min(count, part["qty"])
    over = others + count - part["qty"]
    for other in list(counts):
        less = max(0, min(over, counts[other]))
        counts[other] -= less
        over -= less
    save_uses(part, counts | {printer: count})
    return part


def take_off(part, printer):
    counts = uses(part)
    if counts.pop(printer, 0):
        save_uses(part, counts)


def trim(part, printer):
    """Never more in use than there are. `printer`, where the count was changed, is the first to have less."""
    counts = uses(part)
    over = sum(counts.values()) - part["qty"] if part["state"] == "here" else sum(counts.values())
    for one in sorted(counts, key=lambda one: one != printer):
        less = max(0, min(over, counts[one]))
        counts[one] -= less
        over -= less
    save_uses(part, counts)
