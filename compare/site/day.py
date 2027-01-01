"""
What the two made-up printers of the household do all day. It goes by the time of day, so it's the same every day and
goes on where it should be after a restart.

    python day.py <folder>     follows the clock, for as long as it runs
"""

import copy
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path[:0] = [str(ROOT / "compare"), str(ROOT / "compare/python.tmp/tests"), str(ROOT / "compare/site")]

import support  # noqa: E402
from household import H3C, P2S, SPOOLS, filament, tag_of  # noqa: E402
from stand_ins import Notes  # noqa: E402
from stand_ins.printer import Printer, make_certificate  # noqa: E402

PORT = 8883
EVERY = 5  # seconds between two reports
WARM_UP = 6  # minutes
NOTHING = 255  # what an AMS says when no filament is loaded

# (when it starts, how long it takes in minutes, what, the slots or tools it takes turns with, layers)
P2S_DAY = [
    ("00:00", 385, "Marble tower", [1, 2], 612),
    ("07:10", 95, "Herb markers", [0], 84),
    ("09:00", 210, "Ripple vase", [3], 720),
    ("13:00", 100, "Dice tower", [2], 340),
    ("15:05", 235, "Lighthouse", [0, 1], 905),
    ("19:20", 75, "Phone dock", [2], 210),
    ("20:50", 185, "Robot buddy", [3, 0], 455),
]
H3C_DAY = [
    ("01:00", 300, "Mountain bookends", [1, 3], 780),
    ("08:00", 250, "Chess set", [3, 1], 415),
    ("12:45", 170, "Gear fidget", [1, 2, 4], 160),
    ("16:10", 330, "Bird feeder", [2, 4], 690),
    ("22:15", 90, "Cookie cutters", [2], 95),
]
PAUSED = ("Dice tower", 40, 52)  # someone has to look at it, from this minute to that one
DRIES = (11 * 60, 17 * 60)  # the AMS HT


def minutes(clock):
    hours, rest = clock.split(":")
    return int(hours) * 60 + int(rest)


def at_work(day, now):
    """The print of this minute, or the one before it. -> (its number, minutes since it began, the print)"""
    for number, job in reversed(list(enumerate(day))):
        if now >= minutes(job[0]):
            return number, now - minutes(job[0]), job
    return len(day) - 1, now + 24 * 60 - minutes(day[-1][0]), day[-1]


def tray(place, number, now):
    """What a slot says about the spool in it. All of them get a little lighter during the day."""
    line, color, left, _, _ = next(spool for spool in SPOOLS if spool[4] == place)
    known = filament(line, color)
    used = 60 * now / (24 * 60)
    about = {"id": str(number), "state": 11, "tray_type": line.split(" ")[0].split("-")[0], "tray_sub_brands": line}
    about |= {"tray_info_idx": known["id"], "tray_color": known["hex"][0].lstrip("#") + "FF", "tray_uuid": tag_of(place)}
    about |= {"cols": [color.lstrip("#") + "FF" for color in known["hex"]], "tray_weight": "1000"}
    return about | {"remain": max(0, round((left - used) / 10))}


def progress(job, number, since):
    """What both kinds of printer say about a print, `since` minutes after it began."""
    _, takes, name, _, layers = job
    done = min(1, max(0, (since - WARM_UP) / (takes - WARM_UP)))
    stage = "FINISH" if since >= takes else "PREPARE" if since < WARM_UP else "RUNNING"
    if name == PAUSED[0] and PAUSED[1] <= since < PAUSED[2]:
        stage = "PAUSE"
    about = {"gcode_state": stage, "subtask_name": name, "subtask_id": str(3000 + number), "task_id": str(3000 + number)}
    about |= {"mc_percent": int(done * 100), "mc_remaining_time": max(0, round(takes - since))}
    return stage, about | {"layer_num": int(done * layers), "total_layer_num": layers, "wifi_signal": "-52dBm"}


def turn(job, since):
    """Which of the print's slots or tools it's using. They change every seven minutes."""
    return job[3][int(since // 7) % len(job[3])]


def warmth(since, takes, idle, hot):
    if since < WARM_UP:
        return round(idle + (hot - idle) * since / WARM_UP, 1)
    return float(hot) if since < takes else round(max(idle, hot - (since - takes) * 12), 1)


def p2s(now):
    """The whole status of the P2S at a minute of the day."""
    number, since, job = at_work(P2S_DAY, now)
    stage, about = progress(job, number, since)
    slot = turn(job, since)
    drying = max(0, round(DRIES[1] - now)) if now >= DRIES[0] else 0
    units = [
        {"id": "0", "info": "2003", "humidity": "4", "humidity_raw": "24", "temp": "26.1", "dry_time": 0, "tray": [tray(f"A{n + 1}", n, now) for n in range(4)]},
        {"id": "128", "info": "2004", "humidity": "5", "humidity_raw": "17", "temp": "55.0" if drying else "25.2", "dry_time": drying, "tray": [tray("B1", 0, now)]},
    ]  # fmt: skip
    ams = {"ams": units, "tray_exist_bits": "1000f", "tray_now": str(NOTHING if stage == "FINISH" else slot)}
    warm = {"nozzle_temper": warmth(since, job[1], 24.8, 220), "bed_temper": warmth(since, job[1], 23.6, 55)}
    return about | warm | {"chamber_temper": 31.0, "nozzle_diameter": "0.4", "nozzle_type": "hardened_steel", "ams": ams}


def h3c(now):
    """The whole status of the H3C at a minute of the day."""
    number, since, job = at_work(H3C_DAY, now)
    stage, about = progress(job, number, since)
    tool = None if stage == "FINISH" else turn(job, since)
    report = support.rack_report("H3C", tool, loaded=(1, 2, 3, 4), fitted=(1, 2, 3, 4, 5))
    report["ams"]["ams"][-1]["tray"][:4] = [tray(f"C{n + 1}", n, now) | {"state": 283} for n in range(4)]
    warm = {"bed_temper": warmth(since, job[1], 22.9, 60), "chamber_temper": 29.0}
    return report | about | warm


def minute_of_day():
    now = time.localtime()
    return now.tm_hour * 60 + now.tm_min + now.tm_sec / 60


def main(folder):
    printers = []
    for settings, status in ((P2S, p2s), (H3C, h3c)):
        certificate = folder / f"{settings['model']}.pem"
        if not certificate.exists():  # the server remembers it, so it stays the same
            with tempfile.TemporaryDirectory() as made:
                contents = make_certificate(Path(made), settings["model"]).read_text()
            certificate.touch(0o600)
            certificate.write_text(contents)
        printers.append((Printer(settings["ip"], PORT, certificate, settings["code"], status(minute_of_day())), status))
    print("the made-up printers are on", flush=True)
    while True:
        now = minute_of_day()
        for printer, status in printers:
            printer.notes = Notes()  # nobody reads them here, so they mustn't pile up
            printer.status = status(now)
            printer.say(copy.deepcopy(printer.status))
        time.sleep(EVERY)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
