"""Made-up versions of what the servers talk to. Each notes what it was asked, so both servers can be compared in that too."""

import threading
import time


class Notes:
    """What a stand-in was asked, and how long after the start."""

    def __init__(self):
        self.lock, self.started, self.listed = threading.Lock(), time.time(), []

    def add(self, what, connection=0):
        with self.lock:
            self.listed.append((connection, {"after": time.time() - self.started} | what))

    def so_far(self):
        """Connection by connection: which one is noticed first, that one ends or the next begins, is up to chance."""
        with self.lock:
            return [what for _, what in sorted(self.listed, key=lambda note: note[0])]
