"""
Printer hours, print statistics and the maintenance list.

Past prints come from the Bambu account (a read-only request) and from printshop's own log.
Nothing here writes to Bambu or the printer.
"""

import re
import threading
import time
from datetime import date, datetime, timedelta

from . import models
from .common import load_json, number, write_json

HOUR, DAY = 3600, 86400
MONTH_OF_DAYS = 30
SAME_PRINT = 20 * 60  # two starts this close together, in seconds, are the same print
COUNTERS_EVERY = HOUR
HISTORY_PAGES = 60

# Bambu ties the P2S axes to how much it prints: (hours a day at least, months between) for each
AXES = {"xy": ((5, 1), (1, 2), (0, 3)), "z": ((5, 3), (1, 4), (0, 5))}
GREASE_Z = "0501-0400-0003-0002"  # the printer's health code for "the Z lead screws need grease"

# Each comes round after a number of `prints` or `days`, or by AXES. `must` is what Bambu requires,
# and `uses` finds the spares it takes among the accessories.
TASKS = [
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
TASK_IDS = {task["id"] for task in TASKS}


# ── what the printer says about itself ──


def live_readings(state, model):
    """Temperatures and Wi-Fi strength, leaving out what isn't known or the model doesn't measure."""
    wifi = re.match(r"-\d+", str(state.get("wifi_signal") or ""))
    readings = {
        "nozzle": round(within(state.get("nozzle_temper"), 400)),
        "bed": round(within(state.get("bed_temper"), 150)),
        "chamber": round(within(state.get("chamber_temper"), 90)),
        "wifi": int(wifi[0]) if wifi else 0,
    }
    measured = models.MODELS.get(model, models.MODELS[models.FIRST]).readings
    return {name: value for name, value in readings.items() if value and name in measured}


def health_codes(state):
    """The printer's warnings, written the way Bambu's website lists them."""
    warnings = state.get("hms")
    codes = []
    for warning in warnings if isinstance(warnings, list) else []:
        try:
            value = int(warning["attr"]) << 32 | int(warning["code"])
        except (KeyError, TypeError, ValueError):
            continue
        codes.append("-".join(f"{value >> shift & 0xFFFF:04X}" for shift in (48, 32, 16, 0)))
    return codes[:6]


# ── past prints, from the account ──


def timestamp(text):
    try:
        return datetime.fromisoformat(str(text).replace("Z", "+00:00")).timestamp()
    except ValueError:
        return 0


def within(value, limit):
    """The value as a number, or 0 if it's missing or can't be right."""
    value = number(value, 0)
    return value if 0 < value < limit else 0


def parse_task(task):
    """A print from the account, or None if it hasn't ended or makes no sense."""
    status = str(task.get("status"))
    finished = status in ("2", "finished", "success")
    if not finished and status not in ("3", "failed"):
        return None
    start = timestamp(task.get("startTime"))
    if not start:
        return None
    seconds = timestamp(task.get("endTime")) - start
    if seconds < 60:  # no real end time: a finished one took about as long as planned
        seconds = within(task.get("costTime"), 30 * DAY) if finished else 0
    if not 0 < seconds <= 30 * DAY:
        return None
    return {
        "name": str(task.get("title") or task.get("designTitle") or "")[:120],
        "start": start,
        "end": start + seconds,
        "ok": finished,
        "grams": within(task.get("weight"), 20000),
        "mm": within(task.get("length"), 1e7) * 10,
        "serial": str(task.get("deviceId") or ""),
    }


def tasks_in(reply):
    if not isinstance(reply, dict):
        return []
    tasks = reply.get("hits") or reply.get("tasks") or []
    return [t for t in tasks if isinstance(t, dict) and re.fullmatch(r"\d{1,20}", str(t.get("id") or ""))]


class Usage:
    """Adds up the prints so far, including the one that's running."""

    def __init__(self, prints, running_since, now):
        self.prints, self.running_since, self.now = prints, running_since, now
        self.running = now - running_since if running_since else 0
        starts = [p["start"] for p in prints] + ([running_since] if running_since else [])
        self.first = min(starts, default=0)

    def seconds_since(self, start):
        ended = sum(max(0, min(p["end"], self.now) - max(p["start"], start)) for p in self.prints)
        return ended + (self.now - max(self.running_since, start) if self.running_since else 0)

    def hours_a_day(self):
        """Over the last 60 days, or since the first print if that's more recent."""
        span = 60 * DAY
        if self.first:
            span = max(7 * DAY, min(span, self.now - self.first))
        return self.seconds_since(self.now - span) / HOUR / (span / DAY)

    def prints_since(self, start):
        return sum(p["start"] >= start for p in self.prints) + bool(self.running_since and self.running_since >= start)

    def totals(self):
        finished = [p for p in self.prints if p["ok"]]
        longest = max(finished, key=lambda p: p["end"] - p["start"], default=None)
        month = datetime.now().replace(day=1, hour=0, minute=0, second=0, microsecond=0).timestamp()
        return {
            "hours": round((sum(p["end"] - p["start"] for p in self.prints) + self.running) / HOUR, 1),
            "month": round(self.seconds_since(month) / HOUR, 1),
            "daily": round(self.hours_a_day(), 1),
            "prints": len(self.prints),
            "good": len(finished),
            "kg": round(sum(p["grams"] for p in self.prints) / 1000, 2),
            "meters": round(sum(p["mm"] for p in self.prints) / 1000),
            "longest": longest and {"name": longest["name"], "mins": round((longest["end"] - longest["start"]) / 60)},
            "since": self.first or None,
        }


class Maintenance:
    def __init__(self, folder):
        self.lock = threading.RLock()
        self.file, self.history_file = folder / "care.json", folder / "history.json"
        self.data = load_json(self.file, dict)
        self.history = load_json(self.history_file, dict)  # {Bambu's task id: what parse_task() returns}
        self.data.setdefault("done", {})  # {task: {"at": when, "before": the time before that}}
        self.data.setdefault("since", time.time())
        self.counters_saved = 0

    def fetch_history(self, call):
        """
        `call(path)` returns Bambu's parsed reply. Prints come newest first, so this stops at the first page
        that holds nothing new.
        """
        fresh, seen, after = {}, set(), ""
        for _ in range(HISTORY_PAGES):
            reply = call("/v1/user-service/my/tasks?limit=50" + (f"&after={after}" if after else ""))
            tasks = {str(task["id"]): task for task in tasks_in(reply)}
            found = {i: parse_task(task) for i, task in tasks.items() if i not in seen}
            new = {i: p for i, p in found.items() if p and self.history.get(i) != p}
            fresh |= new
            seen |= tasks.keys()
            if not new or list(tasks)[-1] == after:
                break
            after = list(tasks)[-1]
        if fresh:
            with self.lock:
                self.history |= fresh
                write_json(self.history_file, self.history)

    def record_counters(self, care):
        """Keeps the printer's own upkeep counters, first and latest, so their meaning can be worked out."""
        if not isinstance(care, list):
            return
        counters = {str(x.get("id")): str(x.get("info")) for x in care if isinstance(x, dict)}
        with self.lock:
            kept = self.data.setdefault("printer", {})
            unchanged = counters == (kept.get("last") or {}).get("care")
            if not counters or unchanged or time.time() - self.counters_saved < COUNTERS_EVERY:
                return
            kept["last"] = {"at": time.time(), "care": counters}
            kept.setdefault("first", kept["last"])
            self.counters_saved = time.time()
            write_json(self.file, self.data)

    # ── what the page shows ──

    def view(self, log, serial, codes, parts, model):
        now = time.time()
        running = next((p["started"] for p in reversed(log) if not p.get("ended")), None)
        if running and now - running >= 30 * DAY:
            running = None
        usage = Usage(self.all_prints(log, serial), running, now)
        with self.lock:
            done, since = dict(self.data["done"]), self.data["since"]
        tasks = [
            self.view_task(task, (done.get(task["id"]) or {}).get("at") or 0, since, usage, codes, parts)
            for task in (TASKS if model else [])  # no printer picked, so no printer's jobs
        ]
        return usage.totals() | {"account": bool(self.history), "tasks": tasks, "codes": codes}

    def all_prints(self, log, serial):
        """The account's prints, plus the ones it doesn't know about, such as those sent over the network."""
        with self.lock:
            history = dict(self.history)
        if serial and any(p["serial"] == serial for p in history.values()):
            history = {i: p for i, p in history.items() if p["serial"] == serial}
        prints = list(history.values())
        starts = [p["start"] for p in prints]
        for p in log:
            if p.get("job") in history or any(abs(s - p["started"]) < SAME_PRINT for s in starts):
                continue
            if p.get("ended") and p.get("result") in ("finished", "stopped"):
                prints.append(
                    {
                        "name": p["name"],
                        "start": p["started"],
                        "end": p["ended"],
                        "ok": p["result"] == "finished",
                        "grams": sum((p.get("used") or {}).values()),
                        "mm": 0,
                    }
                )
        return sorted(prints, key=lambda p: p["start"])

    @staticmethod
    def view_task(task, last, since, usage, codes, parts):
        # Nothing logged yet: the axes count from the first print, the rest from when this list began
        start = last or (usage.first or since if task.get("must") else since)
        view = {
            "id": task["id"],
            "name": task["name"],
            "must": bool(task.get("must")),
            "how": task["how"],
            "last": last,
            "from": start,
            "have": spares_for(task, parts),
        }
        if "prints" in task:
            count = usage.prints_since(start)
            view |= {
                "count": count,
                "every": f"{task['prints']} prints",
                "left": task["prints"] - count,
                "unit": "prints",
            }
        else:
            months = months_between(task, usage)
            every = "month" if months == 1 else f"{months} months"
            if task["id"] in AXES:
                every += " at how much you print now"
            due = start + months * MONTH_OF_DAYS * DAY
            view |= {"every": every, "left": round((due - usage.now) / DAY), "unit": "days"}
        just_done = last and usage.now - last < 2 * DAY
        if task["id"] == "z" and GREASE_Z in codes and not just_done:
            view |= {"left": 0, "says": True}
        return view

    # ── "I did this" ──

    def mark(self, body):
        """Logs that a task was done, on a given date or now, or takes the last one back."""
        task = str(body.get("task") or "")
        if task not in TASK_IDS:
            raise ValueError("Unknown task")
        with self.lock:
            done = self.data["done"]
            old = done.get(task)
            if not body.get("undo"):
                done[task] = {"at": time_done(body.get("date"))} | ({"before": old["at"]} if old else {})
            elif old and old.get("before"):
                done[task] = {"at": old["before"]}
            else:
                done.pop(task, None)
            write_json(self.file, self.data)


def spares_for(task, parts):
    if "uses" not in task:
        return []
    return [
        p["name"]
        for p in parts
        if p["kind"] == "care"
        and p["state"] == "here"
        and p["qty"]
        and re.search(task["uses"], p["name"], re.IGNORECASE)
    ]


def months_between(task, usage):
    if task["id"] in AXES:
        return next(months for hours, months in AXES[task["id"]] if usage.hours_a_day() >= hours)
    return task["days"] // MONTH_OF_DAYS


def time_done(given):
    try:
        day = date.fromisoformat(str(given)) if given else date.today()
    except ValueError:
        raise ValueError("Enter a date") from None
    if day > date.today() + timedelta(days=1) or day.year < 2020:
        raise ValueError("Enter a date that has already passed")
    if day >= date.today():
        return time.time()
    return datetime(day.year, day.month, day.day, 12).timestamp()
