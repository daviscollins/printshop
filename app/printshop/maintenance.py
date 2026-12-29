"""
Printer hours, print statistics and the maintenance list.

Past prints come from the Bambu account (a read-only request) and from printshop's own log.
Nothing here writes to Bambu or the printer.
"""

import math
import re
import threading
import time
from datetime import date, datetime, timedelta

from . import models, tools
from .accessories import fits_model
from .catalog import hex_colors
from .common import load_json, log, number, write_json
from .in_use import ams_model, used
from .printers import FIRST_ID

HOUR, DAY = 3600, 86400
MONTH_OF_DAYS = 30
SAME_PRINT = 20 * 60  # two starts this close together, in seconds, are the same print
COUNTERS_EVERY = HOUR
HISTORY_PAGES = 60

CODES_SHOWN = 6  # of the printer's warnings
MOST_HOURS = 100_000  # that a printer's screen can say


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
    described = models.MODELS.get(model, models.MODELS[models.FIRST])
    measured = described.readings
    if described.tools:
        readings["nozzle"] = tools.mounted_temperature(state)
    if described.nozzles:  # one reading each, and none that could be either's
        del readings["nozzle"]
        readings = nozzle_temperatures(state, described.nozzles) | readings
        measured += described.nozzles
    return {name: value for name, value in readings.items() if value and name in measured}


def nozzle_temperatures(state, names):
    """{"main": …, "auxiliary": …}. `temp` holds the current temperature in its low 16 bits, the target above."""
    block = (state.get("device") or {}).get("extruder") or {}
    found = {}
    for item in block.get("info") if isinstance(block.get("info"), list) else []:
        if not isinstance(item, dict):
            continue
        at, temp = int(number(item.get("id"), -1)), item.get("temp")
        # not through `number`, which turns away anything as big as the packed value
        if 0 <= at < len(names) and isinstance(temp, int):
            found[names[at]] = round(within(temp & 0xFFFF, 400))
    return {name: found[name] for name in sorted(found, key=lambda n: n != "main")}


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
    return codes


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
    # The weight is what the whole print was sliced to need, so one that stopped early used a part of it
    planned = within(task.get("costTime"), 30 * DAY)
    done = min(1, seconds / planned) if planned and not finished else 1
    split = split_of(task)
    return {
        "name": str(task.get("title") or task.get("designTitle") or "")[:120],
        "start": start,
        "end": start + seconds,
        "ok": finished,
        "grams": round(within(task.get("weight"), 20000) * done, 2),
        "mm": within(task.get("length"), 1e7) * 10,
        "serial": str(task.get("deviceId") or ""),
        "split": [part | {"grams": round(part["grams"] * done, 2)} for part in split],
    }


def split_of(task):
    """
    What a print needs of each filament. The field isn't documented, so it only counts if it adds up to the whole.
    """
    parts = task.get("amsDetailMapping")
    split = []
    for part in parts if isinstance(parts, list) else []:
        if not isinstance(part, dict) or not (grams := within(part.get("weight"), 20000)):
            continue
        split.append(
            {
                "grams": grams,
                "type": str(part.get("targetFilamentType") or part.get("filamentType") or "")[:30],
                "hex": hex_colors([part.get("targetColor") or part.get("sourceColor")]),
                "filament": str(part.get("filamentId") or "")[:20],
            }
        )
    total = within(task.get("weight"), 20000)
    return split if abs(sum(part["grams"] for part in split) - total) <= max(1, total * 0.05) else []


def tasks_in(reply):
    if not isinstance(reply, dict):
        return []
    tasks = reply.get("hits") or reply.get("tasks") or []
    return [t for t in tasks if isinstance(t, dict) and re.fullmatch(r"\d{1,20}", str(t.get("id") or ""))]


# ── the hours already on a printer, typed from its screen ──


def parse_hours(typed):
    """The hours as a number, or None for an empty field, which clears them."""
    given = str(typed).strip()
    if not given:
        return None
    given = re.sub(r"(?i)\s*(h|hours?)$", "", given)
    if re.fullmatch(r"[0-9]{1,3}([.,][0-9]{3})+", given):  # 1.234 is a thousand in one country and one in another
        raise ValueError("Leave out the comma or point between thousands, like 1234")
    number_ = r"(?:[0-9]+|[0-9]{1,3}(?:[\s'’][0-9]{3})+)(?:[.,][0-9]{1,2})?"
    grouped = r"[0-9]{1,3}(?:(?:,[0-9]{3})+\.|(?:\.[0-9]{3})+,)[0-9]{1,2}"
    if not re.fullmatch(f"{number_}|{grouped}", given):
        raise ValueError("Enter a number, like 968")
    whole, _, decimals = re.sub(r"[\s'’]", "", given).replace(",", ".").rpartition(".")
    hours = float(f"{whole.replace('.', '')}.{decimals}" if whole else decimals)
    if hours > MOST_HOURS:
        raise ValueError("That's too many hours")
    return hours


def is_reading(entry):
    if not isinstance(entry, dict):
        return False
    return 0 <= number(entry.get("hours"), -1) <= MOST_HOURS and number(entry.get("at"), 0, limit=1e11) > 0


class Usage:
    """
    Adds up the prints so far, including the one that's running. With a `reading` from the printer's screen, the total
    is that and what was printed after it, so it doesn't matter when an older print turns up.
    """

    def __init__(self, prints, running_since, now, reading=None):
        self.prints, self.running_since, self.now, self.reading = prints, running_since, now, reading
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

    def known(self):
        return (sum(p["end"] - p["start"] for p in self.prints) + self.running) / HOUR

    def hours(self):
        if not self.reading:
            return self.known()
        return self.reading["hours"] + self.seconds_since(self.reading["at"]) / HOUR

    def totals(self):
        finished = [p for p in self.prints if p["ok"]]
        longest = max(finished, key=lambda p: p["end"] - p["start"], default=None)
        month = datetime.now().replace(day=1, hour=0, minute=0, second=0, microsecond=0).timestamp()
        return {
            "hours": round(self.hours(), 1),
            "known": round(self.known(), 1),
            "reading": self.reading and {"hours": self.reading["hours"], "at": self.reading["at"]},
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
        self.counters_saved = {}  # {printer: when}
        self.told_fields = False

    def of(self, printer):
        """What's kept for one printer. The first one's is at the top of the file. Hold the lock."""
        if printer == FIRST_ID:
            return self.data
        kept = self.data.setdefault("printers", {}).setdefault(printer, {})
        kept.setdefault("done", {})
        kept.setdefault("since", time.time())
        return kept

    def use(self, model, printer=FIRST_ID):
        """
        Upkeep belongs to one printer. On a change of model what was done is put aside under the old one, and
        what was done on the new one before comes back.
        """
        with self.lock:
            data = self.of(printer)
            old = data.get("model") or (models.FIRST if printer == FIRST_ID else "")
            if not model or model == old:
                return
            shelved = data.setdefault("shelved", {})
            if old:
                shelved[old] = {"done": data["done"], "since": data["since"]}
            data.pop("dryer", None)
            kept = shelved.pop(model, {})
            data |= {"model": model, "done": kept.get("done", {}), "since": kept.get("since", time.time())}
            write_json(self.file, self.data)

    def remember_dryer(self, has, printer=FIRST_ID):
        """Whether the AMS has a dryer, kept so its upkeep doesn't come and go with the connection."""
        with self.lock:
            if has != self.has_dryer(printer):
                self.of(printer)["dryer"] = has
                write_json(self.file, self.data)

    def has_dryer(self, printer=FIRST_ID):
        with self.lock:
            return bool(self.of(printer).get("dryer"))

    # ── the hours on the printer's screen ──

    def readings(self):
        """[(where it is in the list, a reading)], the newest first. Hold the lock."""
        kept = self.data.get("readings")
        found = [(i, r) for i, r in enumerate(kept if isinstance(kept, list) else []) if is_reading(r)]
        return sorted(found, key=lambda pair: pair[1]["at"], reverse=True)

    def find_reading(self, printer, serial, model):
        """
        Which reading is a printer's, as readings() gives it, or None. It's one machine's, told by its serial number,
        and goes by the id and model only while a serial number is missing on either side. Hold the lock.
        """
        readings = self.readings()
        if serial and (own := next((pair for pair in readings if pair[1].get("serial") == serial), None)):
            return own
        for pair in readings:
            is_same = pair[1].get("printer") == printer and pair[1].get("model") == model
            if is_same and not (serial and pair[1].get("serial")):
                return pair
        return None

    def reading(self, printer, serial, model):
        with self.lock:
            found = self.find_reading(printer, serial, model)
            return dict(found[1]) if found else None

    def set_reading(self, printer, serial, model, hours):
        """Keeps what the printer's screen says now in place of what it said before. None forgets it."""
        with self.lock:
            found = self.find_reading(printer, serial, model)
            kept = self.data.get("readings")
            kept = list(kept) if isinstance(kept, list) else []
            if found:
                del kept[found[0]]
            if hours is not None:
                about = {"printer": printer, "model": model, "serial": serial or ""}
                kept.append(about | {"hours": hours, "at": time.time()})
            self.data["readings"] = kept
            write_json(self.file, self.data)

    def claim_reading(self, printer, serial, model):
        """The printer's serial number is known, so a reading entered before that is this machine's from now on."""
        with self.lock:
            own = [r for _, r in self.readings() if r.get("printer") == printer and r.get("model") == model]
            unclaimed = next((r for r in own if not r.get("serial")), None)
            if not serial or not unclaimed:
                return
            unclaimed["serial"] = serial
            newest = self.find_reading(printer, serial, model)[1]
            self.data["readings"] = [
                r for r in self.data["readings"] if r is newest or not is_reading(r) or r.get("serial") != serial
            ]
            write_json(self.file, self.data)

    def fetch_history(self, call):
        """
        `call(path)` returns Bambu's parsed reply. Prints come newest first, so this stops at the first page
        that holds nothing new.
        """
        fresh, seen, after = {}, set(), ""
        for _ in range(HISTORY_PAGES):
            reply = call("/v1/user-service/my/tasks?limit=50" + (f"&after={after}" if after else ""))
            tasks = {str(task["id"]): task for task in tasks_in(reply)}
            if not after:
                self.tell_fields(tasks)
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

    def tell_fields(self, tasks):
        """Logs once what Bambu calls the parts of a print, never what's in them, so split_of() can be checked."""
        if tasks and not self.told_fields:
            self.told_fields = True
            parts = next(iter(tasks.values())).get("amsDetailMapping")
            fields = sorted(parts[0]) if isinstance(parts, list) and parts and isinstance(parts[0], dict) else None
            log("history: a print's filaments have", ", ".join(map(str, fields)) if fields else "no details")

    def all_history(self):
        with self.lock:
            return dict(self.history)

    def record_counters(self, care, printer=FIRST_ID):
        """Keeps the printer's own upkeep counters, first and latest, so their meaning can be worked out."""
        if not isinstance(care, list):
            return
        counters = {str(x.get("id")): str(x.get("info")) for x in care if isinstance(x, dict)}
        with self.lock:
            kept = self.of(printer).setdefault("printer", {})
            unchanged = counters == (kept.get("last") or {}).get("care")
            if not counters or unchanged or time.time() - self.counters_saved.get(printer, 0) < COUNTERS_EVERY:
                return
            kept["last"] = {"at": time.time(), "care": counters}
            kept.setdefault("first", kept["last"])
            self.counters_saved[printer] = time.time()
            write_json(self.file, self.data)

    def has_seen(self, model):
        """Whether the account's prints say there's been a printer of this model."""
        with self.lock:
            return any(models.model_of_serial(p["serial"]) == model for p in self.history.values())

    # ── what the page shows ──

    def view(self, log, serial, codes, parts, model, has=(), printer=FIRST_ID, others=(), strays=None, known=""):
        """
        `log` is the printer's own prints, `codes` every warning it shows, and `has` what a job may need that not
        every printer has. For `others` and `strays` see all_prints(). `known` is the serial number of one that was
        added again and isn't connected yet, which says only whose reading it is.
        """
        now = time.time()
        running = next((p["started"] for p in reversed(log) if not p.get("ended")), None)
        if running and now - running >= 30 * DAY:
            running = None
        reading = self.reading(printer, serial or known, model)
        usage = Usage(self.all_prints(log, serial, model, others, strays), running, now, reading)
        with self.lock:
            own = self.of(printer)
            done, since = dict(own["done"]), own["since"]
        fitting = [p for p in parts if fits_model(p, model)]
        kind = models.MODELS.get(model)  # no printer picked, so no printer's jobs
        tasks = [
            self.view_task(task, kind.axes, (done.get(task["id"]) or {}).get("at") or 0, since, usage, codes, fitting)
            for task in (kind.tasks if kind else [])
            if applies(task, parts, has, printer)
        ]
        return usage.totals() | {"account": bool(self.history), "tasks": tasks, "codes": codes[:CODES_SHOWN]}

    def all_prints(self, log, serial, model, others=(), strays=None):
        """
        The account's prints, plus the ones it doesn't know about, such as those sent over the network. Another
        model's aren't this printer's, whatever the connected one was saved as, and nor are those with the serial
        number of one of the `others`. With several printers, `strays` are the models that prints from a printer that isn't
        set up can be of to count here, so none counts twice. "" is a model that can't be told.
        """
        strays = ("", model) if strays is None else strays
        with self.lock:
            history = {
                i: p
                for i, p in self.history.items()
                if (serial and p["serial"] == serial)
                or (p["serial"] not in others and (models.model_of_serial(p["serial"]) or "") in strays)
            }
        log = [p for p in log if not model or p.get("model", models.FIRST) == model]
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
    def view_task(task, axes, last, since, usage, codes, parts):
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
        elif "hours" in task:
            whole = bool(usage.reading and not last)  # never logged, so it's as old as the printer
            printed = usage.hours() if whole else usage.seconds_since(start) / HOUR
            view |= {"all": True} if whole else {}
            view |= {
                "count": int(printed),
                "every": f"{task['hours']} hours of printing",
                "left": math.ceil(round(task["hours"] - printed, 3)),
                "unit": "hours",
            }
        elif "days" not in task and task["id"] not in axes:  # it waits for a warning
            view |= {"every": "when the printer asks", "left": None, "unit": "asked"}
        else:
            days = days_between(task, axes, usage)
            every = spelled(days)
            if task["id"] in axes:
                every += " at how much you print now"
            due = start + days * DAY
            view |= {"every": every, "left": round((due - usage.now) / DAY), "unit": "days"}
        just_done = last and usage.now - last < 2 * DAY
        if not just_done and any(code in codes for code in task.get("codes", ())):
            view |= {"left": 0, "says": True}
        return view

    # ── "I did this" ──

    def mark(self, body, model, printer=FIRST_ID):
        """Logs that a task was done, on a given date or now, or takes the last one back."""
        task = str(body.get("task") or "")
        if model not in models.MODELS or task not in [t["id"] for t in models.MODELS[model].tasks]:
            raise ValueError("Unknown task")
        with self.lock:
            done = self.of(printer)["done"]
            old = done.get(task)
            if not body.get("undo"):
                done[task] = {"at": time_done(body.get("date"))} | ({"before": old["at"]} if old else {})
            elif old and old.get("before"):
                done[task] = {"at": old["before"]}
            else:
                done.pop(task, None)
            write_json(self.file, self.data)


def correct_model(care, log, model, before, printer=FIRST_ID):
    """
    Moves the prints logged under `before` when the printer turns out to have been `model` all along, unless there
    really was one of the other, whose prints they may be.
    """
    if not care.has_seen(before):
        log.change_model(model, before, printer)


def applies(task, parts, has=(), printer=FIRST_ID):
    """
    Whether a job is for what's here. One may need something the printer has to have, or name the AMS units it's for,
    and then it's left out only if the units set up are all others.
    """
    if "needs" in task and task["needs"] not in has:
        return False
    units = {ams_model(p["name"]) for p in parts if p["kind"] == "gear" and used(p, printer) and p["state"] == "here"}
    units -= {None, ""}
    return "ams" not in task or not units or bool(units & set(task["ams"]))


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
        # The toolhead has a grease of its own, and neither will do for the other
        and ("toolhead" in p["name"].lower()) == ("toolhead" in task["uses"])
    ]


def days_between(task, axes, usage):
    if task["id"] in axes:
        return MONTH_OF_DAYS * next(months for hours, months in axes[task["id"]] if usage.hours_a_day() >= hours)
    return task["days"]


def spelled(days):
    """"month", "3 months", "week" or "10 days", to follow "every"."""
    if days % MONTH_OF_DAYS == 0:
        months = days // MONTH_OF_DAYS
        return "month" if months == 1 else f"{months} months"
    return "week" if days == 7 else f"{days} days"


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
