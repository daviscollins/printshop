"""Made-up versions of what the servers talk to. Each notes what it was asked, so both servers can be compared in that too."""

import threading
import time


class Notes:
    """What a stand-in was asked, and how long after the start."""

    def __init__(self):
        self.lock, self.started, self.listed = threading.Lock(), time.time(), []

    def add(self, what):
        with self.lock:
            self.listed.append({"after": time.time() - self.started} | what)

    def so_far(self):
        with self.lock:
            return list(self.listed)
