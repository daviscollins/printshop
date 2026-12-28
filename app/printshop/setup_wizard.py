"""
The printer and Bambu account, as set up from the page. web/src/setup/ is the wizard that calls this.

The default printer is in data/printer.json: its model, and once connected its IP address, serial number, access code
and certificate fingerprint. Secrets come in here and never go back out.
"""

import ipaddress
import re
import threading
import time

from . import bambu, models
from .common import load_json, number, read_json, today, write_json
from .mqtt import PrinterConnection, Refused
from .printer import explain

CONNECTION = ("ip", "serial", "code", "pin")
HOME_NETWORKS = [ipaddress.ip_network(net) for net in ("10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16")]  # as rules.sh
FIRST_REPORT_WITHIN = 10  # seconds
EMAIL_CODE_EVERY = 60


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
        self.file, self.account_file = folder / "printer.json", folder / "bambu.json"
        self.lock = threading.RLock()
        self.code_sent = 0
        self.sync_soon = lambda: None  # set once the account is being followed
        self.model_changed = lambda model, before: None  # set to what keeps things for each model
        self.corrected = lambda model, before: None  # set to what else changes if it was that model all along
        self.ams_picked = lambda ams, before: None  # set to what lists it as equipment
        self.status_found = lambda model, serial, status: None  # set to what follows the printer

    def saved(self):
        try:
            saved = read_json(self.file)
        except ValueError:  # edited by hand
            saved = None
        return saved if isinstance(saved, dict) else {}

    def model(self):
        """The model of the default printer, or "" if none was picked."""
        saved = self.saved()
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
        elif not self.file.exists() and self.was_in_use():
            model = models.FIRST
        else:
            return
        write_json(self.file, saved | {"model": model}, 0o600)

    def was_in_use(self):
        if (self.folder / "care.json").exists():
            return True
        try:
            library = read_json(self.folder / "library.json")
        except ValueError:
            return True  # damaged, but something was there
        return isinstance(library, dict) and bool(library.get("spools") or library.get("parts"))

    def view(self):
        saved = self.saved()
        connection = None
        if saved.get("ip"):
            connection = {"ip": saved["ip"], "serial": saved.get("serial", ""), "has_code": bool(saved.get("code"))}
        return {
            "model": self.model(),
            "ams": saved.get("ams", ""),
            "connection": connection,
            "signed_in": self.account_file.exists(),
        }

    def found(self):
        """The model the connected printer's serial number is, if it's saved as another. The owner switches it."""
        saved = self.saved()
        model = models.model_of_serial(saved.get("serial")) if saved.get("ip") else ""
        return model if models.is_offered(model) and model != self.model() else ""

    # ── the printer ──

    def set_printer(self, body):
        """Saves the model, and the connection if it works. See contracts/http-api.md in specs/001-p1s-support."""
        model = body.get("model")
        if not models.is_offered(model):
            raise ValueError("Pick your printer")
        ams = body.get("ams") or ""
        if ams and ams not in models.MODELS[model].ams:
            raise ValueError("Pick your AMS")
        ip, serial, code = (str(body.get(field) or "").strip() for field in ("ip", "serial", "code"))
        serial = serial.upper()
        if not (ip or serial or code):
            self.save(model, ams=ams)
            return {"saved": True, "connected": False}
        if not re.fullmatch(r"[0-9A-Z]{8,24}", serial):
            raise ValueError("Check the serial number: it's letters and digits, on the printer's label")
        detected = models.model_of_serial(serial)
        if detected is None or (detected and not models.is_offered(detected)):
            *most, last = [name for name, m in models.MODELS.items() if m.offered]
            names = f"{', '.join(most)} and {last}"
            raise ValueError(f"That serial number is another printer. printshop supports only the {names} so far.")
        if detected and detected != model:
            # Never leave the wrong one picked, whatever the owner does next: its upkeep isn't this printer's
            self.save(detected, ams=ams if ams in models.MODELS[detected].ams else "")
            return {"saved": True, "connected": False, "mismatch": detected}
        if not is_at_home(ip):
            raise ValueError("Check the IP address: it should be one on your home network, like 192.168.1.20")
        pin = None
        if not code:
            saved = self.saved()
            if not saved.get("code") or saved.get("serial") != serial:
                raise ValueError("Enter the access code")
            code, pin = saved["code"], saved.get("pin")  # a kept code only goes to the same device
        try:
            fingerprint, status = self.attempt(ip, serial, code, pin)
        except (Refused, OSError, ValueError) as error:
            self.save(model, ams=ams)
            return {"saved": True, "connected": False, "problem": why_not(error, ip)}
        if status:
            self.status_found(model, serial, status)  # before saving, which is what makes the follower reconnect
        self.save(model, {"ip": ip, "serial": serial, "code": code, "pin": fingerprint}, ams)
        return {"saved": True, "connected": True}

    def save(self, model, connection=None, ams=""):
        """Keeps what else is in the file. A connection that's another model's goes."""
        with self.lock:
            before = self.model()
            was_wrong = self.found() == model
            saved = load_json(self.file, dict)
            another = models.model_of_serial(saved.get("serial")) not in (model, "")
            if connection or another:
                saved = {key: value for key, value in saved.items() if key not in CONNECTION}
            ams_before = saved.get("ams", "")
            # One the model can't take is neither kept nor saved
            if saved.get("ams") not in models.MODELS[model].ams:
                saved.pop("ams", None)
            ams = ams if ams in models.MODELS[model].ams else ""
            picked = {"ams": ams} if ams else {}
            write_json(self.file, saved | {"model": model} | picked | (connection or {}), 0o600)
            if model != before:
                self.model_changed(model, before)
                if was_wrong:
                    self.corrected(model, before)
            if ams and ams != ams_before:
                self.ams_picked(ams, ams_before)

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
