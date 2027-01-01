"""A made-up update.sh: takes requests out of the folder it shares with the server, and says how it's going."""

import json
import threading
import time

from . import Notes


class Helper:
    def __init__(self, folder):
        self.request, self.status = folder / "ask/request", folder / "status/update.json"
        self.notes, self.answers, self.stopped = Notes(), True, False
        for file in (self.request, self.status):
            file.parent.mkdir(parents=True, exist_ok=True)
        threading.Thread(target=self.run, daemon=True).start()

    def run(self):
        while not self.stopped:
            if self.answers and self.request.exists():
                asked = self.request.read_text()
                self.request.unlink()
                self.notes.add({"asked": asked})
                code, _, version = asked.strip().partition("\n")
                self.say(id=code, to=version)
            time.sleep(0.05)

    def say(self, **about):
        said = {"from": "1.0.0", "step": "downloading", "reason": "", "at": int(time.time())} | about
        temporary = self.status.with_suffix(".tmp")
        temporary.write_text(json.dumps(said))
        temporary.replace(self.status)

    def close(self):
        self.stopped = True
