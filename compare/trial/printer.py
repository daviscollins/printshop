"""
A made-up P2S for trying the trial: every print takes half a minute, with a break after it.

    python printer.py <address> <file with its certificate> [one]     "one": a new connection ends the one before it
"""

import copy
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path[:0] = [str(ROOT / "compare"), str(ROOT / "tests"), str(ROOT / "compare/site")]

from day import p2s  # noqa: E402
from household import P2S  # noqa: E402
from stand_ins import Notes  # noqa: E402
from stand_ins.printer import SUBSCRIBE, Printer  # noqa: E402

TAKES, BREAK = 30, 10  # seconds


class OnlyOne(Printer):
    def answer(self, connection, number, kind, body):
        if kind == SUBSCRIBE:
            self.hang_up()
        super().answer(connection, number, kind, body)


def status(seconds):
    number, since = divmod(seconds, TAKES + BREAK)
    done = min(1, since / TAKES)
    about = p2s(9 * 60 + 60 + number)  # with everything a P2S says, a minute further each time, so spools get lighter
    job = f"{7000 + number:.0f}"
    about |= {"subtask_name": f"Tiny vase {number:.0f}", "subtask_id": job, "task_id": job}
    about |= {"gcode_state": "RUNNING" if done < 1 else "FINISH"}
    about |= {"mc_percent": int(done * 100), "layer_num": int(done * 200)}
    for slot in about["ams"]["ams"][0]["tray"]:
        slot["remain"] = max(0, slot["remain"] - 2 * int(number + done))  # 20 g for each print
    return about | {"total_layer_num": 200, "nozzle_temper": 200 + since % 7}


if __name__ == "__main__":
    kind = OnlyOne if sys.argv[3:] == ["one"] else Printer
    began = time.time()
    printer = kind(sys.argv[1], 8883, Path(sys.argv[2]), P2S["code"], status(0))
    print("on", flush=True)
    while True:
        printer.notes = Notes()  # nobody reads them here
        printer.status = status(time.time() - began)
        printer.say(copy.deepcopy(printer.status))
        time.sleep(1)
