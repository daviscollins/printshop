"""
Keeps the tools among the accessories in step with the ones a printer has in its rack. Each is an item of its own, so
its notes and hours stay with it.
"""

from collections import Counter

from .common import log, new_id, today
from .in_use import put_on, take_off, used

NAMES = {"cut": "CutTool", "other": "Tool"}  # and anything else prints
PRINT_TOOL = "PrintTool"
HIGH_FLOW = "High flow"


def is_tool(part):
    return part["kind"] == "tool"


def in_rack(parts, printer):
    """{position: the tool there}, for one printer. Two of a model each have a rack."""
    return {p["position"]: p for p in parts if is_tool(p) and used(p, printer) and p.get("position")}


def lowest_free(taken, count):
    return next((position for position in range(1, count + 1) if position not in taken), None)


def signature(tool):
    """What has to change before a position is looked at again. Not its hours or temperature, which always do."""
    return [tool[field] for field in ("fitted", "sn", "kind", "size", "made", "flow", "thick")]


def follow(parts, model, seen, found, last_hours, new_part, printer):
    """
    Matches the reported tools to the items in `parts`: by serial number, then by position, then a spare, then a new
    one. Only positions that changed since `seen`, {position: signature}, are touched, so what was deleted or put away
    by hand stays that way. -> whether anything changed
    """
    news = {tool["n"]: tool for tool in found if seen.get(str(tool["n"])) != signature(tool)}
    changed = bool(news)
    before = in_rack(parts, printer)
    settled = {p["id"] for position, p in before.items() if position not in news}
    chosen = choose(parts, model, news, before, settled, new_part)
    for position, part in before.items():
        if position in news and part["id"] not in settled:
            take_off(part, printer)
            part.pop("position")
            if last_hours.get(position) is not None:
                part["hours"] = last_hours[position]
    for position, part in chosen.items():
        describe(part, position, news[position], printer)
    seen.update({str(position): signature(tool) for position, tool in news.items()})
    for tool in found:
        part = in_rack(parts, printer).get(tool["n"])
        if part and tool["hours"] is not None and part.get("hours") != tool["hours"]:
            part["hours"], changed = tool["hours"], True
    forget_hours(parts)
    return changed


def forget_hours(parts):
    """
    Takes the hours off a loose tool the printer never gave a serial number. Nothing tells it from the others like it,
    so they'd be a guess. Back in the rack, the printer says what they are.
    """
    for part in parts:
        if is_tool(part) and not part["on"] and not part.get("sn"):
            part.pop("hours", None)


def choose(parts, model, news, before, settled, new_part):
    """{position: its item}, for every changed position with a tool in it. Adds them to `settled`."""
    here = [p for p in parts if is_tool(p) and p.get("fits") == model and p["state"] == "here"]
    by_serial = {p["sn"]: p for p in here if p.get("sn")}
    count = Counter(tool["sn"] for tool in news.values())
    fitted = {position: tool for position, tool in news.items() if tool["fitted"]}
    chosen = {}

    def settle(position, part):
        if part and part["id"] not in settled:
            chosen[position] = part
            settled.add(part["id"])

    for position, tool in fitted.items():
        if tool["sn"] and count[tool["sn"]] == 1:
            settle(position, by_serial.get(tool["sn"]))
    for position in fitted:
        if position not in chosen:
            settle(position, before.get(position))
    for position, tool in fitted.items():
        if position not in chosen:
            settle(position, spare(parts, model, tool, settled) or added(parts, model, tool, new_part))
    return chosen


def spare(parts, model, tool, settled):
    """One that could be it: off the printer and never identified, or else on the way or wished for."""
    name = NAMES.get(tool["kind"])

    def could_be(part):
        same_sort = part["name"] == name if name else part["name"] not in NAMES.values()
        unknown = not part["on"] and not part.get("sn") and part["id"] not in settled
        return is_tool(part) and part.get("fits") == model and same_sort and unknown and part["qty"]

    def how_unlike(part):
        states = ("here", "ordered", "wishlist")
        differs = bool(part.get("for_thick")) != tool["thick"], part["size"] not in ("", tool["size"])
        return states.index(part["state"]), *differs

    return min(filter(could_be, parts), key=how_unlike, default=None)


def added(parts, model, tool, new_part):
    name = NAMES.get(tool["kind"], PRINT_TOOL)
    part = new_part(kind="tool", name=name, fits=model, note=f"Found on the printer, {today()}.")
    parts.append(part)
    log(f"accessories: found a new tool at position {tool['n']}")
    return part


def describe(part, position, tool, printer):
    part |= {"position": position, "state": "here", "for_thick": tool["thick"]}
    put_on(part, printer)
    part.pop("was_on", None)
    if tool["sn"]:
        part["sn"] = tool["sn"]
    if tool["size"]:
        part["size"] = tool["size"]
    if tool["made"]:
        part["material"] = tool["made"].capitalize()
    if part["detail"] in ("", HIGH_FLOW):
        part["detail"] = HIGH_FLOW if tool["flow"] == "high" else ""


def one_each(part):
    """An entry for several tools as an item for each."""
    count, part["qty"] = max(1, part["qty"]), 1
    return [part, *({**part, "id": new_id()} for _ in range(count - 1))]
