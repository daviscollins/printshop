"""
The printer and Bambu account, as set up from the page. web/src/setup/ is the wizard that calls this.

A printer has a model, and once connected an IP address, serial number, access code and certificate fingerprint. They're
in data/printer.json, see printers.py. Secrets come in here and never go back out.
"""

import ipaddress
import re
import threading
import time

from . import bambu, models
from .common import new_id, number, read_json, today, write_json
from .mqtt import PrinterConnection, Refused
from .printer import explain
from .printers import FIRST_ID, NEW, PrinterFile

CONNECTION = ("ip", "serial", "code", "pin")
HOME_NETWORKS = [ipaddress.ip_network(net) for net in ("10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16")]  # as rules.sh
FIRST_REPORT_WITHIN = 10  # seconds
EMAIL_CODE_EVERY = 60
LONGEST_NAME = 30  # it has to fit on the tray


def try_printer(ip, serial, code, pin=None):
    """
    Waits for a status. Returns the printer's certificate fingerprint, and the full status if it came, or None.
    `pin` is the fingerprint it has to match.
    """
    connection = PrinterConnection(ip, serial, code, pin)
    try:
        connection.request_status()
        end, seen = time.time() + FIRST_REPORT_WITHIN, False
        while time.time() < end:
            try:
                report = connection.next_report()
            except TimeoutError:
                if seen:
                    break
                raise
            status = report.get("print") if report else None
            if isinstance(status, dict):
                seen = True
                if "gcode_state" in status and "ams" in status:  # everything, not just what changed
                    return connection.fingerprint, status
        if seen:
            return connection.fingerprint, None
    finally:
        connection.close()
    raise Refused("The printer accepted the code but sent nothing back. Check the serial number.")


def is_at_home(ip):
    try:
        address = ipaddress.IPv4Address(ip)
    except ValueError:
        return False
    return any(address in net for net in HOME_NETWORKS)


def why_not(error, ip):
    """What to check after a try that didn't work."""
    if isinstance(error, Refused):
        return str(error)
    if isinstance(error, TimeoutError):
        return "No status arrived. Check the IP address and serial number, and that the printer is on."
    return explain(error, ip)


class Setup:
    def __init__(self, folder, attempt=try_printer):
        self.folder, self.attempt = folder, attempt
        self.printers, self.account_file = PrinterFile(folder), folder / "bambu.json"
        self.lock, self.adding = threading.RLock(), threading.Lock()
        self.code_sent = 0
        self.sync_soon = lambda: None  # set once the account is being followed
        # Each of these is set to something else, and gets the printer's id first
        self.model_changed = lambda printer, model, before: None  # what keeps things for each model
        self.corrected = lambda printer, model, before: None  # what else changes if it was that model all along
        self.ams_picked = lambda printer, ams, before: None  # what lists it as equipment
        self.status_found = lambda printer, model, serial, status: None  # what follows the printer
        self.printer_saved = lambda printer: None  # the same, to connect again
        self.removed = lambda printer: None  # what puts away its things
        self.came_back = lambda printer: None  # the same, to get them out again

    def saved(self, printer=FIRST_ID):
        return self.printers.get(printer)

    def model(self, printer=FIRST_ID):
        """The model of a printer, or "" if none was picked."""
        saved = self.saved(printer)
        if saved.get("model") in models.MODELS:
            return saved["model"]
        return (models.model_of_serial(saved.get("serial")) or models.FIRST) if saved.get("ip") else ""

    def migrate(self):
        """
        Gives an installation from before there were models its model. It has to run before anything writes to the
        data folder, or a new install would look like an old one.
        """
        saved = self.saved()
        if saved.get("model"):
            return
        if saved.get("ip"):
            model = models.model_of_serial(saved.get("serial")) or models.FIRST
        elif not self.printers.path.exists() and self.was_in_use():
            model = models.FIRST
        else:
            return
        self.printers.change(FIRST_ID, lambda saved: saved | {"model": model})

    def was_in_use(self):
        if (self.folder / "care.json").exists():
            return True
        try:
            library = read_json(self.folder / "library.json")
        except ValueError:
            return True  # damaged, but something was there
        return isinstance(library, dict) and bool(library.get("spools") or library.get("parts"))

    def view(self):
        shown = [self.view_printer(entry) for entry in self.printers.all()]
        return {"printers": shown, "signed_in": self.account_file.exists()}

    def view_printer(self, saved):
        connection = None
        if saved.get("ip"):
            connection = {"ip": saved["ip"], "serial": saved.get("serial", ""), "has_code": bool(saved.get("code"))}
        return {
            "id": saved["id"],
            "name": saved["name"],
            "model": self.model(saved["id"]),
            "ams": saved.get("ams", ""),
            "connection": connection,
        }

    def found(self, printer=FIRST_ID):
        """The model a connected printer's serial number is, if it's saved as another. The owner switches it."""
        saved = self.saved(printer)
        model = models.model_of_serial(saved.get("serial")) if saved.get("ip") else ""
        return model if models.is_offered(model) and model != self.model(printer) else ""

    # ── a printer ──

    def which(self, body, may_add=False):
        """The id of the printer a request is about. It's never guessed: that could log or change the wrong one's."""
        asked, listed = body.get("printer"), [entry["id"] for entry in self.printers.all()]
        if may_add and (asked == NEW or not listed):
            return NEW
        if asked:
            if asked not in listed:
                raise ValueError("That printer is no longer set up")
            return asked
        if len(listed) > 1:
            raise ValueError("Pick a printer")
        return listed[0] if listed else FIRST_ID

    def set_printer(self, body):
        """
        Saves the model, and the connection if it works, of a printer that's set up or a new one. The reply has its id,
        so trying again changes that one. See contracts/http-api.md in specs/001-p1s-support and
        specs/009-multiple-printers.
        """
        with self.adding:  # pressed twice, or on two devices
            return self.set_one(self.which(body, may_add=True), body)

    def id_for_new(self, model, serial=""):
        """
        The id for a printer that's being added. One that was removed gets its own back, with its upkeep and things. Until
        there's a serial number it's taken to be the last one of its model that was removed: see right_one().
        """
        gone = self.printers.removed()
        same = [p for p in gone if (p.get("serial") == serial if serial else p.get("model") == model)]
        if same:
            self.printers.bring_back(same[-1]["id"])
            self.came_back(same[-1]["id"])
            return same[-1]["id"]
        is_first = not self.printers.all() and all(p["id"] != FIRST_ID for p in gone)
        return FIRST_ID if is_first else new_id(6)

    def right_one(self, printer, model, serial):
        """The id of the printer with this serial number, when `printer` was only taken to be it or is new."""
        if printer == NEW:
            return self.id_for_new(model, serial)
        known = self.saved(printer).get("known")
        if not known or known == serial:
            return printer
        self.put_away(printer)
        return self.id_for_new(model, serial)

    def put_away(self, printer):
        self.printers.remove(printer)
        self.printer_saved(printer)  # stops following it, so it reports nothing more
        self.removed(printer)

    def remove_printer(self, body):
        """Its desk and connection go. Spools, prints, accessories and its upkeep stay."""
        with self.adding, self.lock:
            printer = self.which(body)
            if not self.saved(printer):
                raise ValueError("That printer is no longer set up")
            self.put_away(printer)

    def rename_printer(self, body):
        name = " ".join(str(body.get("name") or "").split())
        with self.adding, self.lock:
            printer = self.which(body)
            if not self.saved(printer):
                raise ValueError("That printer is no longer set up")
            if not name:
                raise ValueError("Give the printer a name")
            if len(name) > LONGEST_NAME:
                raise ValueError(f"Use a name of up to {LONGEST_NAME} characters")
            if any(p["name"].lower() == name.lower() and p["id"] != printer for p in self.printers.all()):
                raise ValueError(f"You already have a printer called {name}")
            self.printers.change(printer, lambda saved: saved | {"name": name})

    def set_one(self, printer, body):
        model = body.get("model")
        if not models.is_offered(model):
            raise ValueError("Pick your printer")
        ams = body.get("ams") or ""
        if ams and ams not in models.MODELS[model].ams:
            raise ValueError("Pick your AMS")
        ip, serial, code = (str(body.get(field) or "").strip() for field in ("ip", "serial", "code"))
        serial = serial.upper()
        if not (ip or serial or code):
            if printer == NEW:
                printer = self.id_for_new(model)
            self.save(model, ams=ams, printer=printer)
            return {"saved": True, "connected": False, "printer": printer}
        if not re.fullmatch(r"[0-9A-Z]{8,24}", serial):
            raise ValueError("Check the serial number: it's letters and digits, on the printer's label")
        detected = models.model_of_serial(serial)
        if detected is None or (detected and not models.is_offered(detected)):
            *most, last = [name for name, m in models.MODELS.items() if m.offered]
            names = f"{', '.join(most)} and {last}"
            raise ValueError(f"That serial number is another printer. printshop supports only the {names} so far.")
        taken = next((p for p in self.printers.all() if p.get("serial") == serial and p["id"] != printer), None)
        if taken:
            raise ValueError(f"That's your {taken['name']}, which is already set up")
        if detected and detected != model:
            # Never leave the wrong one picked, whatever the owner does next: its upkeep isn't this printer's
            printer = self.right_one(printer, detected, serial)
            self.save(detected, ams=ams if ams in models.MODELS[detected].ams else "", printer=printer)
            return {"saved": True, "connected": False, "mismatch": detected, "printer": printer}
        if not is_at_home(ip):
            raise ValueError("Check the IP address: it should be one on your home network, like 192.168.1.20")
        pin = None
        if not code:
            saved = self.saved(printer)
            if not saved.get("code") or saved.get("serial") != serial:
                raise ValueError("Enter the access code")
            code, pin = saved["code"], saved.get("pin")  # a kept code only goes to the same device
        try:
            fingerprint, status = self.attempt(ip, serial, code, pin)
        except (Refused, OSError, ValueError) as error:
            if printer == NEW:
                printer = self.id_for_new(model, serial)
            self.save(model, ams=ams, printer=printer)
            return {"saved": True, "connected": False, "problem": why_not(error, ip), "printer": printer}
        printer = self.right_one(printer, model, serial)
        if status:
            self.status_found(printer, model, serial, status)  # before saving, which is what makes the follower reconnect
        self.save(model, {"ip": ip, "serial": serial, "code": code, "pin": fingerprint}, ams, printer)
        return {"saved": True, "connected": True, "printer": printer}

    def save(self, model, connection=None, ams="", printer=FIRST_ID):
        """Keeps what else is in the file. A connection that's another model's goes."""
        with self.lock:
            before = self.model(printer)
            was_wrong = self.found(printer) == model
            name = None  # as it is. One that only says the model, like "P2S 2", changes with it.
            if model != before and re.fullmatch(rf"({re.escape(before)}( \d+)?)?", self.saved(printer).get("name", "")):
                name = self.printers.name_for(printer, model)
            ams_before = self.saved(printer).get("ams", "")
            ams = ams if ams in models.MODELS[model].ams else ""
            self.printers.change(printer, lambda saved: self.changed(saved, model, connection, ams, name))
            if model != before:
                self.model_changed(printer, model, before)
                if was_wrong:
                    self.corrected(printer, model, before)
            if ams and ams != ams_before:
                self.ams_picked(printer, ams, ams_before)
            self.printer_saved(printer)

    @staticmethod
    def changed(saved, model, connection, ams, name):
        """What to save of a printer, given what was."""
        another = models.model_of_serial(saved.get("serial")) not in (model, "")
        if connection or another:
            saved = {key: value for key, value in saved.items() if key not in CONNECTION}
        if connection:
            saved.pop("known", None)
        # An AMS the model can't take is neither kept nor saved
        if saved.get("ams") not in models.MODELS[model].ams:
            saved.pop("ams", None)
        if name is not None:
            saved.pop("name", None)
        picked = ({"ams": ams} if ams else {}) | ({"name": name} if name else {})
        return saved | {"model": model} | picked | (connection or {})

    # ── the Bambu account ──

    def bambu_code(self, body):
        """Has Bambu email a sign-in code."""
        email = str(body.get("email") or "").strip()
        if not re.fullmatch(r"[^@\s]+@[^@\s]+\.[^@\s]+", email):
            raise ValueError("Enter your Bambu account's email address")
        with self.lock:
            if time.time() - self.code_sent < EMAIL_CODE_EVERY:
                raise ValueError("A code was just sent. Wait a minute before asking for another.")
            self.code_sent = time.time()
        try:
            bambu.call("POST", "/v1/user-service/user/sendemail/code", {"email": email, "type": "codeLogin"})
        except bambu.CloudError as error:
            raise ValueError(str(error)) from error

    def bambu_login(self, body):
        """Signs in with the emailed code. Only the token is kept."""
        email, code = str(body.get("email") or "").strip(), str(body.get("code") or "").strip()
        if not email or not code:
            raise ValueError("Enter the code from the email")
        try:
            login = bambu.call("POST", "/v1/user-service/user/login", {"account": email, "code": code})
        except bambu.CloudError as error:
            raise ValueError(str(error)) from error
        token = login.get("accessToken")
        if not token:
            if login.get("loginType") == "tfa":
                raise ValueError("This account uses an authenticator app, which printshop doesn't support yet")
            raise ValueError("Bambu didn't accept that code")
        write_json(self.account_file, {"token": token, "saved": today()}, 0o600)
        self.sync_soon()
        try:
            count = len(bambu.fetch_spools(token))
        except bambu.CloudError:
            count = None  # signed in all the same; the next sync will try again
        days = int(number(login.get("expiresIn"), 0) // 86400)
        return {"spools": count, "days": days or None}
