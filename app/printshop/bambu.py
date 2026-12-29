"""The Bambu account: its filament library, past prints and Ideas collection. Read-only, through Bambu's unofficial API."""

import json
import threading
import time
import urllib.error
import urllib.request

from . import spool_sync
from .common import log, read_json
from .config import BAMBU_API

SYNC_EVERY = 15 * 60  # seconds
PAGE_SIZE, MOST_PAGES = 100, 50


class CloudError(Exception):
    """Something the page can show as it is."""


class LoginExpired(CloudError):
    pass


def call(method, path, body=None, token=None):
    headers = {
        "Content-Type": "application/json",
        "Accept": "application/json",
        "User-Agent": "printshop/1.0",
    }
    if token:
        headers["Authorization"] = "Bearer " + token
    data = None if body is None else json.dumps(body).encode()
    request = urllib.request.Request(BAMBU_API + path, data, headers, method=method)
    try:
        with urllib.request.urlopen(request, timeout=25) as response:
            raw = response.read(8_000_000)
    except urllib.error.HTTPError as error:
        raise explain(error, token) from error
    except (OSError, ValueError) as error:
        reason = getattr(error, "reason", None) or error
        raise CloudError(f"Couldn't reach Bambu's servers ({reason})") from error
    if not raw.strip():
        return {}
    try:
        return json.loads(raw)
    except ValueError as error:
        raise CloudError("Bambu's reply wasn't in the expected format") from error


def explain(error, token):
    """Turns an HTTP error into one that says what to do."""
    reply = error.read(4000).decode("utf-8", "replace")
    if error.code == 401 and token:
        return LoginExpired("Your Bambu login expired. Sign in again under Settings, Bambu account.")
    if error.code in (403, 429) and "cloudflare" in reply.lower():
        return CloudError("Bambu's servers turned the request away for now. It retries by itself.")
    try:
        details = json.loads(reply)
        message = details.get("message") or details.get("error")
    except (ValueError, AttributeError):
        message = None
    return CloudError(f"Bambu answered with an error ({error.code}{f': {message}' if message else ''})")


def fetch_spools(token):
    spools = []
    for _ in range(MOST_PAGES):
        path = f"/v1/design-user-service/my/filament/v2?offset={len(spools)}&limit={PAGE_SIZE}"
        reply = call("GET", path, token=token)
        if not is_page(reply):
            raise CloudError("Bambu's reply wasn't in the expected format")
        hits = [h for h in reply.get("hits") or [] if isinstance(h, dict)]
        spools += hits
        total = reply.get("total")
        if not hits or not isinstance(total, int) or len(spools) >= total:
            break
    return spools


def is_page(reply):
    if not isinstance(reply, dict) or not ("hits" in reply or "total" in reply):
        return False
    return isinstance(reply.get("hits"), (list, type(None)))


class BambuAccount(threading.Thread):
    """Copies the account's filament library every 15 minutes, or when asked."""

    def __init__(self, folder, library, care, ideas):
        super().__init__(daemon=True)
        self.settings_file = folder / "bambu.json"
        self.library, self.care, self.ideas = library, care, ideas
        self.printers = lambda: []  # set to what lists the owner's printers
        self.told_fields = False
        self.status, self.error, self.last_sync, self.count = "off", "", 0, None
        self.asked = threading.Event()
        self.reading = False  # whether past prints may still come in

    def sync_soon(self):
        self.reading = True
        self.asked.set()

    def run(self):
        synced_with, due = None, 0
        while True:
            try:
                settings = read_json(self.settings_file)
                changed = self.settings_file.stat().st_mtime if settings else None
            except (ValueError, OSError):
                settings = changed = None
            if not settings:
                self.status = "off"
                self.asked.clear()
                self.reading = False
            elif changed != synced_with or self.asked.is_set() or time.time() >= due:
                self.asked.clear()
                self.sync(settings["token"])
                synced_with, due = changed, time.time() + SYNC_EVERY
            self.asked.wait(3)

    def sync(self, token):
        self.status = "syncing"
        try:
            entries = fetch_spools(token)
            printers = self.printers()
            if len(printers) > 1 and not self.told_fields:
                self.told_fields = spool_sync.tell_fields(entries)
            spool_sync.from_cloud(self.library, entries, printers)
            self.status, self.error = "ok", ""
            self.last_sync, self.count = time.time(), len(entries)
            self.sync_extra("history", self.care.fetch_history, token)
            self.reading = self.asked.is_set()  # the ideas can take a while
            self.sync_extra("ideas", self.ideas.sync, token)
        except LoginExpired as error:
            self.status, self.error = "expired", str(error)
        except CloudError as error:
            self.status, self.error = "error", str(error)
        except Exception as error:
            log("cloud:", repr(error))
            self.status = "error"
            self.error = f"Couldn't read Bambu's library ({type(error).__name__})"
        finally:
            self.reading = self.asked.is_set()

    def sync_extra(self, name, fetch, token):
        try:
            fetch(lambda path: call("GET", path, token=token))
        except LoginExpired:
            raise
        except Exception as error:  # the filament library matters more than these
            log(f"{name}:", repr(error))

    def view(self):
        return {
            "status": self.status,
            "error": self.error,
            "last": self.last_sync,
            "count": self.count,
            "reading": self.reading,
        }
