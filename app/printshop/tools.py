"""The rack of tools on a printer that changes them. One is on the head at a time, and slot N feeds tool N."""

from .common import number

ON_HEAD = 16  # an `id` below this is on the head, and from it up in the rack, in order
FED_FROM_OUTSIDE = 247  # units numbered from here are filament that reaches a tool without an AMS
FIRST_OUTSIDE = 255  # tool 1's, counting down from there
KINDS = {"H": "print", "C": "cut"}
HIGH_FLOW = ("H", "U")
MADE = {"00": "stainless steel", "01": "hardened steel", "05": "tungsten carbide"}


def entries(state):
    """{tool number: what was reported about it}."""
    return {int(item["addr_id"]) + 1: item for item in with_address(rack_of(state).get("info"))}


def rack_of(state):
    rack = (state.get("device") or {}).get("nozzle")
    return rack if isinstance(rack, dict) else {}


def with_address(items):
    items = items if isinstance(items, list) else []
    return [item for item in items if isinstance(item, dict) and number(item.get("addr_id"), -1) >= 0]


def at(item):
    return int(number(item.get("id"), -1))


def merge(known, report):
    """
    Adds a report's `device.nozzle` to what's known. It may hold only the tools that changed, told apart by `addr_id`.
    Their `id` is where they are, so one that arrives on the head sends any other back to the rack.
    """
    changed = with_address(report.get("info"))
    tools = {item["addr_id"]: item for item in with_address(known.get("info"))}
    known.update({key: value for key, value in report.items() if key != "info" or not changed})
    if not changed:
        return
    fitted = known.get("exist") if isinstance(known.get("exist"), int) else None
    moved = {}
    for item in changed:
        before = tools.get(item["addr_id"], {})
        tools[item["addr_id"]] = before | item
        moved[item["addr_id"]] = (at(before), at(tools[item["addr_id"]]))
    if any(0 <= now < ON_HEAD for _, now in moved.values()):
        for address, item in tools.items():
            if address not in moved and 0 <= at(item) < ON_HEAD:
                back = ON_HEAD + int(address)
                moved[address] = (at(item), back)
                tools[address] = item | {"id": back}
    if fitted is not None and "exist" not in report:  # then it still says where they were
        for before, _ in moved.values():
            fitted &= ~(1 << before) if before >= 0 else ~0
        for _, now in moved.values():
            fitted |= 1 << now if now >= 0 else 0
        known["exist"] = fitted
    known["info"] = [tools[address] for address in sorted(tools)]


def merge_outside(known, report):
    """The same for `vir_slot`, a list with an entry for each tool."""
    kept = {str(item["id"]): item for item in known or [] if isinstance(item, dict) and "id" in item}
    for item in report:
        if isinstance(item, dict) and "id" in item:
            emptied = set(item) <= {"id", "state"}
            kept[str(item["id"])] = item if emptied else kept.get(str(item["id"]), {}) | item
    return list(kept.values())


def is_changing(state):
    rack = rack_of(state)
    return rack.get("src_id") is None or rack.get("src_id") != rack.get("tar_id")


def is_moving(state):
    """Whether a tool is on its way. Unlike above, a printer that doesn't say is taken to be at rest."""
    rack = rack_of(state)
    return rack.get("src_id") != rack.get("tar_id")


def place(state, tool, found):
    """Where a tool is: "head", "rack", "empty" for a position without one, or "unknown"."""
    fitted = rack_of(state).get("exist")
    here = at(found[tool]) if tool in found else -1
    if not isinstance(fitted, int):
        return "unknown" if here < 0 else "head" if here < ON_HEAD else "rack"
    if here >= 0 and fitted >> here & 1:
        return "head" if here < ON_HEAD else "rack"
    in_rack = fitted >> (ON_HEAD + tool - 1) & 1
    head_taken = fitted & (1 << ON_HEAD) - 1
    head_known = any(0 <= at(item) < ON_HEAD and fitted >> at(item) & 1 for item in found.values())
    # On the head there's a tool nobody has described, which could be this one
    return "unknown" if in_rack or (head_taken and not head_known) else "empty"


def mounted(state):
    """The number of the tool on the head, or None."""
    found = entries(state)
    return next((tool for tool in found if place(state, tool, found) == "head"), None)


def temperature(item):
    """The current temperature is in the low 16 bits of `temp`, the target above."""
    temp = item.get("temp")
    temp = temp & 0xFFFF if isinstance(temp, int) else 0
    return temp if 0 < temp < 400 else None


def mounted_temperature(state):
    """None without a tool on the head. The report's own `nozzle_temper` can be a parked tool's."""
    tool = mounted(state)
    return temperature(entries(state)[tool]) if tool else None


def view(state, count, printing, loaded, outside):
    """
    Every position, in order. `loaded` holds the slots with filament, as "<unit>-<tray>", and `outside` the filament
    that reaches a tool without an AMS, by the tool's number.
    """
    found = entries(state)
    printing = printing and not is_changing(state)
    head = mounted(state)
    shown = []
    for tool in range(1, count + 1):
        where = place(state, tool, found)
        if tool != head and where == "head":  # there's only one
            where = "unknown"
        item = found.get(tool, {}) if where in ("head", "rack") else {}
        slot = fed_from(item, loaded)
        shown.append(
            {"n": tool, "state": where, "printing": printing and where == "head"}
            | describe(item)
            | {"from": slot, "outside": outside.get(tool) if item and not slot else None}
        )
    return shown


def fitted(state, count):
    """What's in each position, for the accessories. One nothing is known about is left out."""
    found = entries(state)
    shown = []
    for tool in range(1, count + 1):
        where = place(state, tool, found)
        if where != "unknown":
            item = found.get(tool, {}) if where != "empty" else {}
            shown.append({"n": tool, "fitted": where != "empty", "sn": serial_of(item)} | describe(item))
    return shown


def serial_of(item):
    """"" for one without."""
    serial = str(item.get("sn") or "").strip()
    return "" if serial.upper() == "N/A" or not serial.strip("0") else serial


def describe(item):
    code = str(item.get("type") or "").upper()
    kind = KINDS.get(code[:1], "other") if code else ""
    size = number(item.get("diameter"))
    hours = number(item.get("p_t"), -1)
    return {
        "kind": kind,
        "size": f"{size:g}" if kind in ("print", "") and size and 0.1 <= size <= 2 else "",
        "made": MADE.get(code[2:4], "") if kind == "print" else "",
        "flow": "high" if kind == "print" and code[1:2] in HIGH_FLOW else "",
        "thick": kind == "print" and code[1:2] == "T",
        "temp": temperature(item),
        "hours": round(hours / 3600, 1) if hours >= 0 else None,
    }


def fed_from(item, loaded):
    held = int(number(item.get("snow"), -1))
    slot = f"{held >> 8}-{held & 0xFF}"
    return slot if 0 <= held < FED_FROM_OUTSIDE << 8 and slot in loaded else ""


def tool_of_outside(item):
    return FIRST_OUTSIDE + 1 - int(number(item.get("id"), 0))
