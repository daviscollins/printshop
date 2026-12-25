"""Connects the printer and the Bambu account, by asking questions in Terminal. Run it with connect.sh."""

import getpass
import re
import time

from . import bambu
from .common import number, plural, today, write_json
from .mqtt import PrinterConnection, Refused
from .printer import explain

PRINTER_HELP = """
Printer
  The IP address and access code are on the LAN Only page in the P2S settings. Leave LAN Only itself OFF.
  The serial number is under Device Information, and on the printer label.
"""
BAMBU_HELP = """
Bambu filament library
  Signs in with a code Bambu emails you, so no password is needed. The login is saved only on
  this Mac, and printshop only reads from it. This uses an unofficial Bambu API.
"""


def yes(question):
    return input(question + " [Y/n] ").strip().lower() in ("", "y", "yes")


def run(folder):
    print(PRINTER_HELP)
    if yes("Connect the printer?"):
        while not connect_printer(folder / "printer.json") and yes("  Try again?"):
            pass
    print(BAMBU_HELP)
    if yes("Import your Bambu filament library?"):
        try:
            connect_account(folder / "bambu.json")
        except bambu.CloudError as error:
            print(f"  {error}")
    print()


def connect_printer(file):
    """Returns whether it worked."""
    ip = input("  IP address: ").strip()
    serial = input("  Serial number: ").strip().upper()
    code = getpass.getpass("  Access code (stays hidden): ").strip()
    if not re.fullmatch(r"\d{1,3}(\.\d{1,3}){3}", ip) or not re.fullmatch(r"[0-9A-Z]{8,24}", serial) or not code:
        print("  Something is missing or mistyped.")
        return False
    print("  Trying...")
    try:
        fingerprint = try_printer(ip, serial, code)
    except Refused as error:
        print(f"  {error}")
        return False
    except OSError as error:
        if isinstance(error, TimeoutError):
            print("  No status arrived. Check the IP address and serial number.")
        else:
            print("  " + explain(error, ip))
        print("  If those are right, check System Settings > Privacy & Security > Local Network and turn on OrbStack.")
        return False
    write_json(file, {"ip": ip, "serial": serial, "code": code, "pin": fingerprint}, 0o600)
    print("  Connected.")
    return True


def try_printer(ip, serial, code):
    """Waits for a first report. Returns the printer's certificate fingerprint."""
    connection = PrinterConnection(ip, serial, code)
    try:
        end = time.time() + 15
        while time.time() < end:
            report = connection.next_report()
            if report and report.get("print"):
                return connection.fingerprint
    finally:
        connection.close()
    raise Refused("The printer accepted the code but sent nothing back. Check the serial number.")


def connect_account(file):
    address = input("  Bambu account email: ").strip()
    bambu.call("POST", "/v1/user-service/user/sendemail/code", {"email": address, "type": "codeLogin"})
    code = input("  Code from the email: ").strip()
    login = bambu.call("POST", "/v1/user-service/user/login", {"account": address, "code": code})
    token = login.get("accessToken")
    if not token:
        if login.get("loginType") == "tfa":
            raise bambu.CloudError("This account uses an authenticator app, which printshop doesn't support yet")
        raise bambu.CloudError("Bambu didn't accept that code")
    count = len(bambu.fetch_spools(token))
    write_json(file, {"token": token, "saved": today()}, 0o600)
    print(f"  Signed in. Found {plural(count, 'spool')}.")
    days = int(number(login.get("expiresIn"), 0) // 86400)
    if days:
        print(f"  The login lasts about {plural(days, 'day')}.")
