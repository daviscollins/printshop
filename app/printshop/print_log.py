"""What came out of the printer, in data/prints.json."""

import os
import re
import time

from .common import load_json, new_id, write_json
from .models import FIRST
from .model_names import simplify
from .printers import FIRST_ID

LEAST_USED = 10  # grams; the printer's own estimate moves by less than this without a print


class PrintLog:
    def __init__(self, folder, lock, on_change):
        self.file, self.lock, self.on_change = folder / "prints.json", lock, on_change
        self.prints = load_json(self.file, list)  # oldest first

    def write(self):
        write_json(self.file, self.prints)
        self.on_change()

    def copy(self):
        with self.lock:
            return [dict(p) for p in self.prints]

    def track(self, job, weights, fed=None, emptied=()):
        """
        Called with every report. `weights` is {spool id: grams} for the tagged spools now loaded, `fed` is
        {spool id: {slot, line, color, hex, edge, empty}} for those being printed from (`edge` if it's nearly gone,
        `empty` if it reads 0 g), and `emptied` the slots with nothing in them. Returns the spools that have just run out.
        """
        name = str(job.get("subtask_name") or "").strip()
        if not name:
            return []
        job_id = str(job.get("subtask_id") or "0")
        if job_id == "0":  # it was sent over the local network
            job_id = str(job.get("task_id") or "0")
        stage = str(job.get("gcode_state") or "").upper()
        printer = job.get("printer") or FIRST_ID
        ran_out = []
        with self.lock:
            running = self.running(printer)
            is_same = running and running["name"] == name and running["job"] == job_id
            if stage in ("RUNNING", "PAUSE", "PREPARE") and not is_same:
                if running:
                    running |= {"ended": time.time(), "result": "unknown"}
                self.start(name, job_id, weights, job.get("model"), printer)
                if stage != "PREPARE":
                    self.note_rolls(self.prints[-1], fed or {})
            elif stage in ("FINISH", "FAILED") and is_same:
                before = running.pop("left", None) or {}
                used = {i: grams - weights[i] for i, grams in before.items() if i in weights}
                running.pop("slots", None)
                wins = [i for i in running.get("edge", []) if i not in running.get("ran_out", [])]
                if stage == "FINISH" and wins:
                    running["wins"] = wins  # it was nearly gone, and made it to the end
                running |= {
                    "ended": time.time(),
                    "result": "finished" if stage == "FINISH" else "stopped",
                    "used": {i: round(grams) for i, grams in used.items() if grams >= LEAST_USED},
                }
            elif stage in ("RUNNING", "PAUSE") and is_same:
                ran_out = [i for i, slot in running.get("slots", {}).items() if slot in emptied]
                ran_out = [i for i in ran_out if i not in running.get("ran_out", [])]
                if ran_out:
                    running["ran_out"] = running.get("ran_out", []) + ran_out
                if not (self.note_rolls(running, fed or {}) or ran_out):
                    return []
            else:
                return []
            self.write()
        return ran_out

    def latest(self, printer):
        """A printer's last print, or None. Hold the lock."""
        return next((p for p in reversed(self.prints) if (p.get("printer") or FIRST_ID) == printer), None)

    def running(self, printer):
        """The print a printer is on, or None. Hold the lock."""
        latest = self.latest(printer)
        return latest if latest and not latest.get("ended") else None

    def last(self, printer):
        """How a printer's last print went, without its name. None if it's still going or there was none."""
        with self.lock:
            latest = self.latest(printer)
            return {key: latest[key] for key in ("result", "ended")} if latest and latest.get("ended") else None

    def in_print(self, printer=FIRST_ID):
        """The spools the running print has used so far, also those waiting for their color's next turn."""
        with self.lock:
            return set((self.running(printer) or {}).get("fed", []))

    @staticmethod
    def note_rolls(entry, fed):
        """Notes the spools feeding a print. Returns whether that added anything."""
        changed = False
        for spool_id, roll in fed.items():
            slots = entry.setdefault("slots", {})  # where each one is, until the print ends
            if spool_id not in entry.setdefault("fed", []):
                entry["fed"].append(spool_id)
                changed = True
            if slots.get(spool_id) != roll["slot"]:
                slots[spool_id] = roll["slot"]
                changed = True
            for mark in ("edge", "empty"):
                if roll.get(mark) and spool_id not in entry.setdefault(mark, []):
                    entry[mark].append(spool_id)
                    changed = True
            entry.setdefault("rolls", {})[spool_id] = {key: roll[key] for key in ("line", "color", "hex")}
        return changed

    def start(self, name, job_id, weights, model, printer=FIRST_ID):
        self.prints.append(
            {
                "id": new_id(),
                "name": name,
                "job": job_id,
                "model": model or FIRST,
                "printer": printer,
                "started": time.time(),
                "ended": None,
                "result": "",
                "left": weights,
            }
        )

    def assign(self, print_id, path):
        """Says which file a print was, or that it was none of them."""
        with self.lock:
            entry = next((p for p in self.prints if p["id"] == print_id), None)
            if not entry:
                raise ValueError("That print isn't in the log")
            entry["file"] = path
            self.write()

    def change_model(self, model, before, printer=FIRST_ID):
        """The printer was this model all along, so what was logged under the other is its own."""
        with self.lock:
            for entry in self.prints:
                if entry.get("model", FIRST) == before and (entry.get("printer") or FIRST_ID) == printer:
                    entry["model"] = model
            self.write()

    def give_up(self, printer):
        """The printer was removed, so how its print ends will never be known."""
        with self.lock:
            if running := self.running(printer):
                running |= {"ended": time.time(), "result": "unknown"}
                self.write()

    def rename_project(self, old, new):
        for entry in self.prints:
            if str(entry.get("file") or "").startswith(old + "/"):
                entry["file"] = new + entry["file"].removeprefix(old)
        self.write()

    def follow(self, moves):
        """A file that moved in the Finder keeps the prints said to be it, so they stay matched."""
        with self.lock:
            followed = False
            for entry in self.prints:
                if (path := str(entry.get("file") or "")) in moves:
                    entry["file"] = moves[path]
                    followed = True
            if followed:
                self.write()


def match_file(name, started, models):
    """
    Which file a print came from, or None. Bambu Studio names a print after the file or the project's title.
    `models` is [(path, file, what's in it)].
    """
    name = simplify(re.sub(r"(?i)(_plate_?\d+|\.gcode|\.3mf)+$", "", name))
    best, best_rank = None, None
    for path, file, info in models:
        stem = simplify(os.path.splitext(os.path.basename(path))[0])
        titles = [simplify((info.get("meta") or {}).get(k, "")) for k in ("title", "profiletitle")]
        shared = 0
        if stem == name:
            score = 3
        elif len(stem) > 5 and name.startswith(stem):
            score, shared = 2, len(stem)
        elif name and name in titles:
            score = 1
        else:
            continue
        existed = file["mtime"] <= started + 120
        rank = (score, shared, existed, file["mtime"])
        if best_rank is None or rank > best_rank:
            best, best_rank = path, rank
    return best
