#!/usr/bin/env python3
"""
How fast both servers answer and how much memory they use, with the same made-up household and its two printers reporting.

  compare/measure.py [minutes]     3 unless it's said

They take turns answering, so whatever else the computer does slows both down alike.
"""

import http.client
import shutil
import statistics
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

from container import ROOT, go_inside

go_inside()

sys.path.insert(0, str(ROOT / "compare/site"))
import day  # noqa: E402
import household  # noqa: E402
from servers import prepare_app  # noqa: E402

# What the page asks for before it shows anything, and right after
ASKED = ("/", "/api/state", "/api/projects", "/api/catalog", "/api/usage")
day.EVERY = 1  # second, as a real printer does while it prints


class Server:
    def __init__(self, name, program, port, app, made):
        self.name, self.port, folder = name, port, Path(tempfile.mkdtemp())
        shutil.copytree(made, folder, dirs_exist_ok=True)
        environment = {
            "PATH": "/usr/local/bin:/usr/bin:/bin", "TZ": "America/New_York", "APP_DIR": str(app), "PORT": str(port),
            "DATA_DIR": str(folder / "data"), "PRINTS_DIR": str(folder / "prints"), "PRINTS_ON": "1",
            "BAMBU_API": "http://127.0.0.1:9", "RELEASES_API": "http://127.0.0.1:9", "BAMBU_MQTT_PORT": str(day.PORT),
        }  # fmt: skip
        begun = time.monotonic()
        self.process = subprocess.Popen(program, env=environment, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        while not self.answers():
            time.sleep(0.002)
        self.start = time.monotonic() - begun
        self.took = {path: [] for path in ASKED}
        self.sizes = []

    def answers(self):
        try:
            return self.ask("/api/ping")[0] == 200
        except OSError:
            return False

    def ask(self, path):
        begun = time.perf_counter()
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=10)
        try:
            connection.request("GET", path, headers={"Host": "localhost"})
            answer = connection.getresponse()
            answer.read()
            return answer.status, (time.perf_counter() - begun) * 1000
        finally:
            connection.close()

    def memory(self):
        """MB: all that's loaded, and only what's its own and not a part of a file."""
        lines = Path(f"/proc/{self.process.pid}/smaps_rollup").read_text().splitlines()[1:]
        sizes = {line.split(":")[0]: int(line.split()[1]) / 1024 for line in lines}
        return sizes["Rss"], sizes["Anonymous"]

    def worked(self):
        """Seconds of a processor it used so far."""
        fields = Path(f"/proc/{self.process.pid}/stat").read_text().rpartition(")")[2].split()
        return (int(fields[11]) + int(fields[12])) / 100


def main():
    minutes = float(sys.argv[1]) if len(sys.argv) > 1 else 3
    app, made = Path(tempfile.mkdtemp()), Path(tempfile.mkdtemp())
    prepare_app(app)
    household.make(made)
    threading.Thread(target=day.main, args=(made,), daemon=True).start()
    time.sleep(2)
    servers = [
        Server("today's", ["python", "-B", str(app / "server.py")], 8081, app, made),
        Server("new", ["printshop", "serve"], 8082, app, made),
    ]
    time.sleep(5)  # both look through the projects first
    before, begun = [server.worked() for server in servers], time.monotonic()
    while time.monotonic() - begun < minutes * 60:
        for path in ASKED:
            for server in servers:
                status, took = server.ask(path)
                assert status == 200, (server.name, path, status)
                server.took[path].append(took)
        for server in servers:
            server.sizes.append(server.memory())
        time.sleep(0.5)

    def row(what, of):
        print(f"{what:32}" + "".join(f"{of(server):>14}" for server in servers))

    row(f"{minutes:g} minutes", lambda server: server.name)
    row("ready after starting", lambda server: f"{server.start * 1000:.0f} ms")
    for path in ASKED:
        row(f"{path}, usually", lambda server: f"{statistics.median(server.took[path]):.2f} ms")
        row("  19 of 20 within", lambda server: f"{statistics.quantiles(server.took[path], n=20)[-1]:.2f} ms")
    row("memory at first", lambda server: f"{server.sizes[0][0]:.1f} MB")
    row("  at the end", lambda server: f"{server.sizes[-1][0]:.1f} MB")
    row("  at most", lambda server: f"{max(rss for rss, _ in server.sizes):.1f} MB")
    row("  only its own, at the end", lambda server: f"{server.sizes[-1][1]:.1f} MB")
    seconds = time.monotonic() - begun
    worked = {server.name: server.worked() - first for server, first in zip(servers, before)}
    row("work", lambda server: f"{worked[server.name] / seconds * 100:.1f} %")


if __name__ == "__main__":
    main()
