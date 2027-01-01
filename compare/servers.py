"""Runs a server on a copy of made-up data, with stand-ins of its own to talk to, and asks it things."""

import base64
import fcntl
import hashlib
import http.client
import itertools
import json
import os
import shutil
import signal
import socket
import struct
import subprocess
import tempfile
import time
from pathlib import Path

from container import PYTHON, ROOT
from stand_ins.helper import Helper
from stand_ins.printer import Printer, make_certificate
from stand_ins.web import Website

DATA = ROOT / "compare/data"
PUBLIC = "shop.example.test"
LONG_AGO = 1_750_000_000
PORTS = itertools.count(20000)  # below the ones that the system gives to connections, which could be taken by then
PATIENCE = 8  # seconds to wait for something that should happen soon
READING = 90  # and for reading a screenshot, on a slow computer that does a lot at once
NOT_BUILT = "This part isn't built yet."
UNCOMPARED = ("date", "server", "connection", "content-length")  # the body itself is compared
TOKENS = {"owner away": "made-up-owner-token", "guest": "made-up-guest-token"}

# A build of the page that only says that it's one
PAGE = {
    "index.html": '<!doctype html>\n<html lang="en"><body>A made-up page</body></html>\n',
    "version.json": '{"version": "1.6.1", "release": true}',
    "assets/index-abc.js": "export {}\n",
    "assets/index-abc.css": "body {}\n",
    "assets/notes.txt": "not for the page\n",
}


class Broken(Exception):
    """The comparison itself doesn't work."""


def add_addresses():
    """Gives this container the addresses of made-up printers. Setup only takes ones on a home network."""
    with socket.socket() as s:
        for number, last in enumerate((20, 21, 22, 23), 1):
            for request, address in ((0x8916, f"192.168.1.{last}"), (0x891C, "255.255.255.255")):  # the address, its mask
                about = struct.pack("16sH2s4s8s", f"lo:{number}".encode(), socket.AF_INET, b"", socket.inet_aton(address), b"")
                fcntl.ioctl(s, request, about)


def fingerprint(text):
    return hashlib.sha256(text.encode()).hexdigest()


def prepare_app(app, source=PYTHON / "app"):
    """The server's own files, with a made-up page."""
    for name in ("printshop", "static"):
        shutil.copytree(source / name, app / name)
    shutil.copy(source / "server.py", app)
    for name, text in PAGE.items():
        (app / "dist" / name).parent.mkdir(parents=True, exist_ok=True)
        (app / "dist" / name).write_text(text)


class Server:
    """`program` is the command that starts it, and `app` where its page and static files are."""

    def __init__(self, program, app, case, certificates):
        self.program, self.case = program, case
        self.folder = Path(tempfile.mkdtemp())
        self.data, self.prints, updates = (self.folder / name for name in ("data", "prints", "updates"))
        self.kept, self.process = {}, None
        self.now = case.get("now", time.time())  # the same for both servers
        self.printers, self.saves = {}, {}
        self.lay_out(certificates)
        self.bambu, self.github = Website(case.get("bambu")), Website(case.get("github"))
        self.helper = Helper(updates)
        self.port = next(PORTS)
        self.environment = {
            "PATH": os.environ["PATH"],
            "TZ": os.environ["TZ"],
            "PYTHONUNBUFFERED": "1",
            "APP_DIR": str(app),
            "DATA_DIR": str(self.data),
            "PRINTS_DIR": str(self.prints),
            "PRINTS_ON": "1",
            "PORT": str(self.port),
            "PUBLIC_HOST": PUBLIC,
            "BAMBU_API": self.bambu.address,
            "RELEASES_API": self.github.address,
            "UPDATES_DIR": str(updates),
            "UPDATES": "1",
            "INSTALL_DIR": "/Users/pat/printshop",
            "BAMBU_MQTT_PORT": str(next((printer.port for printer in self.printers.values()), 8883)),
        } | case.get("environment", {})

    # ── what it starts with ──

    def lay_out(self, certificates):
        name = self.case.get("data", "new")
        source = DATA / name
        if name != "new" and not source.is_dir():  # a new installation has nothing at all
            raise Broken(f"There's no {source}")
        for name, folder in (("data", self.data), ("prints", self.prints)):
            if (source / name).is_dir():
                shutil.copytree(source / name, folder)
            else:
                folder.mkdir()
        times = json.loads((source / "times.json").read_text()) if (source / "times.json").exists() else {}
        for file in [*self.prints.rglob("*"), *self.data.rglob("*")]:
            at = times.get(str(file.relative_to(self.folder)), LONG_AGO)  # Git doesn't keep these
            os.utime(file, (at, at))
        for name, contents in self.case.get("files", {}).items():
            file = self.folder / name
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_text(contents if isinstance(contents, str) else json.dumps(contents, indent=1, ensure_ascii=False))
            os.utime(file, (LONG_AGO, LONG_AGO))
        self.edit("auth.json", self.add_sessions)
        if not self.case.get("checks_updates"):
            self.edit("updates.json", lambda saved: saved | {"tried": self.now, "worked": self.now, "failures": 0})
        self.edit("printer.json", lambda saved: self.start_printers(saved, certificates) or None)
        for name in ("auth.json", "printer.json", "bambu.json"):
            if (self.data / name).exists():
                (self.data / name).chmod(0o600)

    def write(self, name, contents, file=None, days_old=None):
        """As if it was changed by hand while the server runs. `file` is one in compare/files."""
        path = self.folder / name
        path.parent.mkdir(parents=True, exist_ok=True)
        if file:
            path.write_bytes((ROOT / "compare/files" / file).read_bytes())
        else:
            path.write_text(contents if isinstance(contents, str) else json.dumps(contents))
        if days_old is not None:  # otherwise it looks like it's still being saved
            os.utime(path, (LONG_AGO - days_old * 86400,) * 2)

    def edit(self, name, change):
        """Unless it's one that can't be read, which is then what the case is about."""
        file = self.data / name
        try:
            changed = change(json.loads(file.read_text()) if file.exists() else {})
        except (ValueError, TypeError, AttributeError):
            return
        if changed is not None:
            file.write_text(json.dumps(changed, indent=1, ensure_ascii=False))

    def add_sessions(self, saved):
        """Signs in an owner and a guest."""
        until = self.now + 7 * 86400
        saved.setdefault("keys", [])
        saved.setdefault("sessions", {})
        saved["sessions"][fingerprint(TOKENS["owner away"])] = {"until": until, "key": "made-up-key"}
        saved["sessions"][fingerprint(TOKENS["guest"])] = {"until": until, "guest": "9e570001"}
        guest = {"id": "9e570001", "name": "Sam", "hash": fingerprint("made-up"), "made": LONG_AGO, "seen": None}
        saved.setdefault("guests", []).append(guest)
        return saved

    def start_printers(self, saved, certificates):
        """One at every address that's saved, or that the case has. Each has a certificate, and that's what was saved."""
        entries, port = [saved, *saved.get("more", [])], 0
        about = {entry["ip"]: {"code": entry.get("code")} for entry in entries if entry.get("ip")}
        for ip, more in self.case.get("printers", {}).items():
            about[ip] = about.get(ip, {}) | more
        for ip, printer in about.items():
            if printer.get("off"):
                continue
            made = Printer(ip, port, certificates[ip], printer.get("code", "11111111"), printer.get("status"))
            made.pin = pin_of(certificates[ip])
            self.printers[ip], port = made, made.port
        for entry in entries:
            if entry.get("pin") and entry.get("ip") in certificates and not about[entry["ip"]].get("replaced"):
                entry["pin"] = pin_of(certificates[entry["ip"]])
        return saved

    # ── running ──

    def start(self):
        self.log = open(self.folder / "log", "ab")
        self.process = subprocess.Popen(self.program, env=self.environment, stdout=self.log, stderr=self.log)
        end = time.time() + 10
        while time.time() < end:
            if self.process.poll() is not None:
                break
            try:
                if self.request("GET", "/api/ping", {"Host": "localhost"})["status"] == 200:
                    return
            except OSError:
                time.sleep(0.02)
        raise Broken(f"{self.program[0]} doesn't start: {(self.folder / 'log').read_text()[-800:]}")

    def stop(self):
        if self.process:
            self.process.send_signal(signal.SIGKILL)
            self.process.wait()
            self.log.close()
            self.process = None

    def close(self):
        self.stop()
        for other in (*self.printers.values(), self.bambu, self.github, self.helper):
            other.close()
        shutil.rmtree(self.folder)

    # ── asking ──

    def request(self, method, path, headers, body=None, patience=PATIENCE):
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=patience)
        try:
            connection.request(method, path, body, headers)
            answer = connection.getresponse()
            return {"status": answer.status, "headers": self.read_headers(answer), "body": read_body(answer)}
        finally:
            connection.close()

    @staticmethod
    def read_headers(answer):
        found = {}
        for name, value in answer.getheaders():
            if name.lower() not in UNCOMPARED:
                found.setdefault(name.lower(), []).append(value)
        return found

    def ask(self, method, step, role):
        path = self.fill_in(step[method.lower()])
        headers = {"Host": "localhost"} if role == "owner" else {"Host": PUBLIC, "X-Printshop-Public": "1"}
        if role in TOKENS:
            headers["Cookie"] = f"__Host-printshop={TOKENS[role]}"
        body = None
        if method == "POST":
            headers |= {"X-Printshop": "1"} | ({} if role == "owner" else {"Origin": f"https://{PUBLIC}"})
            if "file" in step:
                body = (ROOT / "compare/files" / step["file"]).read_bytes()
            elif "text" in step:
                body = step["text"].encode()
            elif "passkey" in step:
                import passkeys  # what it needs is only in the container

                body = json.dumps(passkeys.answer(PUBLIC, **self.fill_in(step["passkey"]))).encode()
            else:
                body = json.dumps(self.fill_in(step.get("body", {})), ensure_ascii=False).encode()
        headers |= self.fill_in(step.get("headers", {}))
        return self.request(method, path, {name: value for name, value in headers.items() if value is not None}, body, READING if "file" in step else PATIENCE)

    def fill_in(self, value):
        """Puts in what was kept from earlier answers: "$egg" is what `keep` called egg."""
        if isinstance(value, dict):
            return {key: self.fill_in(item) for key, item in value.items()}
        if isinstance(value, list):
            return [self.fill_in(item) for item in value]
        if isinstance(value, str):
            if value.startswith("$") and value[1:] in self.kept:
                return self.kept[value[1:]]
            for name, kept in self.kept.items():
                value = value.replace(f"${name}", str(kept))
        return value

    def say(self, printer, report, desk=None):
        """Has a printer report something, and waits until the server has dealt with it."""
        made = self.printers[printer]
        wait_until(lambda: made.listening, f"nobody listens to the printer at {printer}")
        made.say(report)
        before = time.time()
        made.say({"sequence_id": "0"})  # it's only read when the one before is done with
        wait_until(lambda: self.heard_since(before, desk), f"the report of {printer} wasn't heard")

    def settle(self):
        """Waits until it has looked for updates and listens to every printer it can, and has read what they said."""
        self.wait_for_updates()
        try:
            saved = json.loads((self.data / "printer.json").read_text())
            entries = [saved, *saved.get("more", [])]
        except (OSError, ValueError, AttributeError):
            return
        for entry in entries:
            printer = self.printers.get(entry.get("ip"))
            if printer and entry.get("code") == printer.code and entry.get("pin") in (None, printer.pin):
                count = -1
                while count != (count := len(printer.told)):  # it may connect anew meanwhile, after setup
                    end = time.time() + 1  # a P1S isn't asked for everything again when setup just did
                    while not printer.is_followed() and time.time() < end:
                        time.sleep(0.02)
                    self.say(entry["ip"], {"sequence_id": "0"}, entry.get("id", "first"))

    def wait_for_updates(self):
        """The check that comes with starting, if there's one. It says when it last tried."""
        if not self.case.get("checks_updates") or self.reads("settings").get("check_updates") is False:
            return
        end = time.time() + PATIENCE
        while time.time() - self.reads("updates").get("tried", 0) > 3600 and time.time() < end:
            time.sleep(0.05)

    def reads(self, name):
        """What's in one of its files, or nothing."""
        try:
            return dict(json.loads((self.data / f"{name}.json").read_text()))
        except (OSError, ValueError, TypeError):
            return {}

    def wait_until_quiet(self):
        """Until it has asked Bambu and GitHub everything that it was going to."""
        for site in (self.bambu, self.github):
            count = -1
            while count != (count := len(site.notes.so_far())) and count:
                time.sleep(0.4)

    def heard_since(self, at, desk):
        state = self.request("GET", "/api/state", {"Host": "localhost"})["body"]
        desks = [d for d in state.get("printers", []) if desk in (None, d["id"])]
        return any((d["printer"].get("last") or 0) >= at for d in desks)

    # ── afterwards ──

    def notes(self):
        printers = {f"the printer at {ip}": printer for ip, printer in self.printers.items()}
        others = printers | {"bambu": self.bambu, "github": self.github, "helper": self.helper}
        return {name: other.notes.so_far() for name, other in others.items()}

    def files(self):
        """{path: {mode, contents}} of everything in the data folder and the one with projects."""
        found = {}
        for folder in (self.data, self.prints):
            for file in sorted(folder.rglob("*")):
                about = file.stat()
                name = str(file.relative_to(self.folder))
                if file.is_dir():
                    found[name] = {"folder": True}
                    continue
                found[name] = {"mode": oct(about.st_mode & 0o777), "contents": read_file(file)}
                if folder == self.prints:
                    found[name]["changed"] = about.st_mtime
        return found


def wait_until(is_so, otherwise):
    end = time.time() + PATIENCE
    while not is_so():
        if time.time() > end:
            raise Broken(otherwise)
        time.sleep(0.02)


def pin_of(certificate):
    text = certificate.read_text().partition("-----BEGIN CERTIFICATE-----")[2].partition("-----END")[0]
    return hashlib.sha256(base64.b64decode(text)).hexdigest()


def make_certificates(folder):
    return {f"192.168.1.{last}": make_certificate(folder, f"made-up-{last}") for last in (20, 21, 22, 23)}


def read_bytes(raw):
    try:
        return raw.decode()
    except UnicodeDecodeError:
        return {"bytes": len(raw), "sha": hashlib.sha256(raw).hexdigest()}


def read_body(answer):
    raw = answer.read()
    if raw and "json" in (answer.getheader("Content-Type") or ""):
        return json.loads(raw)
    return read_bytes(raw)


def read_file(file):
    raw = file.read_bytes()
    try:
        return json.loads(raw) if file.suffix == ".json" else read_bytes(raw)
    except ValueError:
        return read_bytes(raw)
