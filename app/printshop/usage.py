"""
How much filament was used, and on what. Worked out when asked, from the account's past prints, printshop's own print
log and what was taken off by hand, so nothing is stored twice.
"""

from bisect import bisect_left

from .catalog import find_color
from .maintenance import SAME_PRINT
from .printers import FIRST_ID

NOTHING = {"line": "", "color": "", "hex": []}


def build(history, log, by_hand, spools, file_of, kg_price=None, serials=None):
    """
    `serials` is {printer: its serial number}, for telling apart prints that two printers started at about one time.
    `history` is {task id: what maintenance.parse_task() returns}, `log` the print log, `file_of` {print's key: path}.
    -> {"since", "lines", "wins"}, where a line is some grams of one filament used by one print or by hand.
    """
    prices = {s["id"]: s["price"] / s["total"] for s in spools if s["price"] is not None and s["total"]}
    known = {s["id"]: {key: s[key] for key in NOTHING} for s in spools}
    lines = []
    for print_ in join(history, log, serials):
        about = {
            "at": print_["at"],
            "print": print_["key"],
            "name": print_["name"],
            "file": file_of.get(print_["key"]) or "",
            "failed": print_["failed"],
        }
        lines += [about | part for part in credit(print_, known)]
    for entry in by_hand:
        about = {"at": entry["at"], "print": "", "name": "", "file": "", "failed": False}
        roll = {key: entry.get(key) or NOTHING[key] for key in NOTHING}
        lines.append(about | roll | {"spool": entry["spool"], "grams": entry["grams"]})
    for line in lines:
        price = prices.get(line["spool"], kg_price / 1000 if kg_price is not None else None)
        line["cost"] = None if price is None else round(line["grams"] * price, 4)
        line["grams"] = round(line["grams"], 1)
    wins = [
        {"at": p["ended"], "spool": spool, "print": p["id"], "name": p["name"], "file": file_of.get(p["id"]) or ""}
        for p in log
        for spool in p.get("wins", [])
    ]
    lines.sort(key=lambda line: line["at"])
    return {"since": lines[0]["at"] if lines else None, "lines": lines, "wins": wins}


def join(history, log, serials=None):
    """Every print that ended, once: the account's, with what the log knows about it, and those only in the log."""
    logged = [p for p in log if p.get("ended") and p.get("result") in ("finished", "stopped")]
    by_job = {p.get("job"): p for p in logged if p.get("job") not in (None, "", "0")}
    by_start = sorted(logged, key=lambda p: p["started"])
    starts = [p["started"] for p in by_start]
    joined, used = [], set()
    for task_id, task in sorted(history.items(), key=lambda item: item[1]["start"]):
        entry = by_job.get(task_id)
        if not entry:
            at = bisect_left(starts, task["start"])
            near = by_start[max(0, at - 1) : at + 1]
            if len(serials or {}) > 1:  # the nearest may be another printer's
                first, last = (bisect_left(starts, task["start"] + away) for away in (-SAME_PRINT, SAME_PRINT))
                near = [p for p in by_start[first:last] if could_be(p, task, serials)]
            near = [p for p in near if abs(p["started"] - task["start"]) < SAME_PRINT]
            near = [p for p in near if p["id"] not in used and p.get("job") not in history]
            entry = min(near, key=lambda p: abs(p["started"] - task["start"]), default=None)
        if entry:
            used.add(entry["id"])
        joined.append(
            {
                "key": entry["id"] if entry else "t" + task_id,
                "name": task["name"] or (entry or {}).get("name", ""),
                "at": task["start"],
                "failed": not task["ok"],
                "grams": task["grams"],
                "split": task.get("split") or [],
                "entry": entry or {},
            }
        )
    for entry in by_start:
        if entry["id"] not in used:
            joined.append(
                {
                    "key": entry["id"],
                    "name": entry["name"],
                    "at": entry["started"],
                    "failed": entry["result"] != "finished",
                    "grams": 0,
                    "split": [],
                    "entry": entry,
                }
            )
    return joined


def could_be(entry, task, serials):
    """Whether the printer a print was logged for may be the one the account has. True if either isn't known."""
    logged = serials.get(entry.get("printer") or FIRST_ID)
    return not logged or not task.get("serial") or logged == task["serial"]


def credit(print_, known):
    """Divides what a print used over the spools it came from. What can't be told keeps an empty material."""
    entry = print_["entry"]
    measured = {i: grams for i, grams in (entry.get("used") or {}).items() if grams > 0}
    rolls = {i: entry.get("rolls", {}).get(i) or known.get(i, NOTHING) for i in [*entry.get("fed", []), *measured]}

    def part(spool, grams):
        return {"spool": spool, "grams": grams} | {key: rolls[spool][key] for key in NOTHING}

    if print_["split"]:
        return [match(piece, rolls, part) for piece in print_["split"]]
    total = print_["grams"] or sum(measured.values())
    if not total:
        return []
    found = sum(measured.values())
    if found > total:  # the printer's estimate moves in big steps, so it can only say how it's divided
        measured = {i: grams * total / found for i, grams in measured.items()}
        found = total
    parts = [part(i, grams) for i, grams in measured.items()]
    rest = total - found
    if rest > 0.5 or not parts:
        left_out = [i for i in rolls if i not in measured]
        if len(left_out) == 1:
            parts.append(part(left_out[0], rest))
        elif not left_out and len(parts) == 1:
            parts[0]["grams"] += rest
        else:
            parts.append(NOTHING | {"spool": None, "grams": rest})
    return parts


def match(piece, rolls, part):
    """One filament of a print as the account lists it, with the spool it must have been."""
    same = [i for i, roll in rolls.items() if roll["hex"] and roll["hex"] == piece["hex"]]
    alike = [i for i, roll in rolls.items() if piece["type"] and roll["line"].upper().startswith(piece["type"].upper())]
    found = [i for i in same if i in alike] or same or (alike if len(rolls) == 1 else [])
    if len(found) == 1:
        return part(found[0], piece["grams"])
    color = find_color(piece["filament"], "", piece["type"], piece["hex"])
    return {
        "spool": None,
        "grams": piece["grams"],
        "line": color["line"] if color else piece["type"],
        "color": color["name"] if color else "",
        "hex": piece["hex"],
    }


def for_guests(usage, visible):
    """Without costs, and without the names of prints and projects a guest can't open. `visible` has their files."""

    def shown(item):
        item = {key: value for key, value in item.items() if key != "cost"}
        return item if item["file"] in visible else item | {k: "" for k in ("name", "file", "project") if k in item}

    return usage | {"lines": [shown(line) for line in usage["lines"]], "wins": [shown(win) for win in usage["wins"]]}
