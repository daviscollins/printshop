"""
The web server: who may ask for what, and which function answers.

There are three kinds of visitor. The owner can do everything. Guests can look, and only at what
guest_state(), guest_view() and guest_files() let through. Everyone else gets the sign-in page. Requests from the home
network are the owner's; ones from the public address need a session cookie (auth.py).
"""

import hashlib
import html
import json
import os
import re
import threading
import urllib.parse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from . import orders, spool_sync
from .catalog import CATALOG
from .common import log, new_id
from .config import (
    BUILT_PAGE,
    DATA,
    DEMO_URL,
    HOSTS,
    LOCAL_CERTIFICATE,
    LOCAL_HTTPS,
    MOVED_HOST,
    PUBLIC_HOST,
    STATIC,
)
from .maintenance import parse_hours
from .model_names import nfc
from .saves import LARGEST_FILE
from .updates import CantInstall, NoHelper, Unreachable

MB = 2**20
# The addresses that get the page itself. web/src/lib/address.ts makes them.
PAGES = re.compile(r"/(usage|equipment|projects(/[^/]+)?)?")
FOREVER = "private, max-age=31536000, immutable"  # for files whose name changes whenever the content does

HTML = "text/html; charset=utf-8"
JSON = "application/json; charset=utf-8"
BUILT_TYPES = {".js": "text/javascript; charset=utf-8", ".css": "text/css; charset=utf-8"}
# Phones fetch these without the sign-in cookie
ICONS = {
    "/icon.svg": ("icon.svg", "image/svg+xml"),
    "/icon-180.png": ("icon-180.png", "image/png"),
    "/icon-192.png": ("icon-192.png", "image/png"),
    "/icon-512.png": ("icon-512.png", "image/png"),
    "/icon-mask.png": ("icon-mask.png", "image/png"),
    "/apple-touch-icon.png": ("icon-180.png", "image/png"),
    "/app.webmanifest": ("app.webmanifest", "application/manifest+json; charset=utf-8"),
}
# Files the browser may show. Anything else is downloaded.
SHOWN_TYPES = {
    ".png": "image/png",
    ".jpg": "image/jpeg",
    ".jpeg": "image/jpeg",
    ".webp": "image/webp",
    ".gif": "image/gif",
    ".pdf": "application/pdf",
    ".mov": "video/quicktime",
    ".mp4": "video/mp4",
    ".m4v": "video/mp4",
    ".webm": "video/webm",
}

LARGEST_BODY = 100_000
LARGEST_PREVIEW = 650_000
LARGEST_ORDER = 25 * MB
LARGEST_SIGN_IN = 40_000
READING_ORDER = threading.Semaphore(1)  # reading a screenshot is heavy, so one at a time

LOOK_ONLY = "Guests can look, not change things"
NO_ACCESS = (1, 13, 30)  # errno: not permitted, permission denied, read-only


class Refuse(Exception):
    """Ends the request with an error the page can show."""

    def __init__(self, status, message):
        super().__init__(message)
        self.status, self.message = status, message


class NotFound(Refuse):
    def __init__(self):
        super().__init__(404, "Not found")


def byte_range(header, size):
    """-> (first, last) from a Range header, or None for the whole file. ValueError if it's outside the file."""
    match = re.fullmatch(r"bytes=(\d{0,18})-(\d{0,18})", (header or "").strip())
    if not match or not any(match.groups()):
        return None
    first, last = match.groups()
    if not first:  # the last so many bytes
        start, end = max(0, size - int(last)), size - 1
    else:
        start, end = int(first), min(int(last or size), size - 1)
    if start > end:
        raise ValueError("Range outside the file")
    return start, end


def actions_for(shop):
    """{path: what answers it}. Each gets the request's JSON and returns the reply, or None for "ok"."""
    library, parts, projects = shop.library, shop.accessories, shop.projects
    return {
        "/api/spool": library.edit,
        "/api/use": library.use,
        "/api/spool/finish": library.finish,
        "/api/spool/reopen": library.reopen,
        "/api/delete": library.delete,
        "/api/slot": lambda body: assign_slot(shop, body),
        "/api/restore": lambda body: restore_deleted(shop, body),
        "/api/low": library.set_low,
        "/api/sync": lambda body: shop.account.sync_soon(),
        "/api/order/add": shop.order_import.add,
        "/api/order/arrived": lambda body: library.orders_arrived(),
        "/api/part": lambda body: parts.edit(body, shop.setup.which(body)),
        "/api/part/use": lambda body: parts.use(body, shop.setup.which(body)),
        "/api/part/delete": parts.delete,
        "/api/part/arrived": parts.arrived,
        "/api/part/kit": lambda body: starter_kit(shop, body),
        "/api/setup/printer": shop.setup.set_printer,
        "/api/setup/printer/name": shop.setup.rename_printer,
        "/api/setup/printer/hours": lambda body: set_hours(shop, body),
        "/api/setup/printer/remove": shop.setup.remove_printer,
        "/api/setup/bambu/code": shop.setup.bambu_code,
        "/api/setup/bambu/login": shop.setup.bambu_login,
        "/api/care": lambda body: mark_care(shop, body),
        "/api/settings": shop.settings.edit,
        "/api/updates/check": lambda body: check_for_updates(shop.updates),
        "/api/updates/seen": shop.updates.see,
        "/api/updates/install": lambda body: install_update(shop.updates, body),
        "/api/guest/new": lambda body: new_guest(shop.auth, body),
        "/api/guest/remove": lambda body: shop.auth.remove_guest(str(body.get("id") or "")),
        "/api/project/new": projects.create,
        "/api/project/edit": projects.edit,
        "/api/project/file": projects.edit_file,
        "/api/project/piece": projects.set_piece,
        "/api/project/favorite": projects.set_favorite,
        "/api/project/drawer": projects.set_drawer_model,
        "/api/project/photo": projects.set_photo,
        "/api/project/small": projects.save_small_picture,
        "/api/project/preview": projects.save_preview,
        "/api/project/move": projects.move,
        "/api/project/restore": projects.restore,
        "/api/project/print": projects.assign_print,
        "/api/project/link": lambda body: new_file_link(shop, body),
    }


def assign_slot(shop, body):
    printer, slot = shop.setup.which(body), body.get("slot")
    shop.library.assign_slot(slot, body.get("spool"), shop.printers.trays(printer).get(slot), printer)


def restore_deleted(shop, body):
    printer = shop.setup.which(body)
    spool_sync.restore_deleted(shop.library, body.get("slot"), shop.printers.trays(printer), printer)


def mark_care(shop, body):
    printer = shop.setup.which(body)
    shop.care.mark(body, shop.setup.model(printer), printer)


def set_hours(shop, body):
    """Saves the hours on a printer's screen. Fewer than printshop knows of may be a slip, so those need `sure`."""
    printer = shop.setup.which(body)
    saved = shop.setup.saved(printer)
    if not saved:
        raise ValueError("Set up your printer first")
    if "hours" not in body:
        raise ValueError("Enter the hours")
    hours = parse_hours(body["hours"])
    if hours is not None and body.get("sure") is not True:
        desk = next((desk for desk in shop.state()["printers"] if desk["id"] == printer), None)
        known = desk["care"]["known"] if desk else 0
        if hours < known:
            return {"saved": False, "known": known}
    shop.care.set_reading(printer, saved.get("serial") or saved.get("known"), shop.setup.model(printer), hours)
    return {"saved": True}


def starter_kit(shop, body):
    printer = shop.setup.which(body)
    if not shop.setup.model(printer):
        raise ValueError("Set up your printer first, so printshop knows what came with it")
    return shop.accessories.add_starter_kit(body, printer)


def check_for_updates(updates):
    try:
        updates.check()
    except Unreachable:
        raise Refuse(502, "Couldn't reach GitHub to check. Try again in a few minutes.") from None
    return updates.view()


def install_update(updates, body):
    try:
        return updates.install(body)
    except CantInstall as error:
        raise Refuse(409, str(error)) from None
    except NoHelper:
        raise Refuse(503, "The computer that runs printshop didn't answer. Update it by hand this time.") from None


def new_guest(auth, body):
    if not PUBLIC_HOST:
        raise ValueError("Guests need the web address, which isn't set up")
    return {"url": auth.add_guest(body.get("name"))}


def new_file_link(shop, body):
    """A link that opens one file without signing in, for Bambu Studio."""
    path = body.get("path")
    shop.projects.folder.path(path)
    return {"url": f"/get/{shop.auth.new_file_link(path)}/{urllib.parse.quote(path.rsplit('/', 1)[-1])}"}


def sign_in_page(demo_url):
    page = (STATIC / "login.html").read_bytes()
    link = f'<p class="demo">Looking for the demo? <a href="{html.escape(demo_url)}">Try it here</a></p>'
    return page.replace(b"<!-- demo -->", link.encode() if demo_url else b"", 1)


class Handler(BaseHTTPRequestHandler):
    """serve() makes a subclass with `shop` and `actions` filled in."""

    shop = None
    actions = {}

    server_version, sys_version = "printshop", ""
    timeout = 30
    cookie = None  # set by signing in or out

    def log_message(self, *_):
        pass

    def handle(self):
        try:
            super().handle()
        except ConnectionError:
            pass  # the browser went away

    # ── who is asking ──

    @property
    def host(self):
        return (self.headers.get("Host") or "").rsplit(":", 1)[0].lower()

    @property
    def is_public(self):
        """From the internet. Caddy marks those requests, and overwrites any mark a visitor sends."""
        marked = self.headers.get("X-Printshop-Public") is not None
        return bool(PUBLIC_HOST) and (marked or self.host == PUBLIC_HOST)

    @property
    def has_moved(self):
        return bool(PUBLIC_HOST) and not self.is_public and self.host == MOVED_HOST

    def role(self):
        """Who is visiting: "owner", "guest" or None for a stranger."""
        return self.shop.auth.role(self.headers.get("Cookie")) if self.is_public else "owner"

    # ── replying ──

    def reply(self, body, status=200, kind=JSON, cache="no-store"):
        if not isinstance(body, bytes):
            body = json.dumps(body, ensure_ascii=False).encode()
        self.send_response(status)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", cache)
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("X-Frame-Options", "DENY")
        self.send_header("Referrer-Policy", "no-referrer")
        if self.cookie:
            self.send_header("Set-Cookie", self.cookie)
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(body)

    def refuse(self, refusal):
        self.reply({"error": refusal.message}, refusal.status)

    def redirect_to_public(self):
        self.send_response(302)
        self.send_header("Location", f"https://{PUBLIC_HOST}/" + self.path.lstrip("/\\"))
        self.send_header("Cache-Control", "no-store")
        self.send_header("Content-Length", "0")
        self.end_headers()

    # ── looking ──

    def do_GET(self):
        try:
            self.answer_get(self.path.partition("?")[0])
        except Refuse as refusal:
            self.refuse(refusal)

    do_HEAD = do_GET

    def answer_get(self, path):
        if path == "/api/ping":
            return self.reply({"ok": True})
        if self.host not in HOSTS:  # stops other websites from reaching this page through the browser
            raise Refuse(403, "Unknown host name")
        if self.has_moved:
            if path.startswith("/api/"):
                raise Refuse(401, f"printshop is now at https://{PUBLIC_HOST}")
            return self.redirect_to_public()
        if path in ICONS:
            name, kind = ICONS[path]
            return self.reply((STATIC / name).read_bytes(), kind=kind)
        if LOCAL_HTTPS and path == "/https":
            return self.reply((STATIC / "https.html").read_bytes(), kind=HTML)
        if LOCAL_HTTPS and path == "/printshop-local.crt":
            return self.send_certificate()
        if path.startswith("/get/"):
            return self.send_linked_file(path.split("/")[2])

        role = self.role()
        if not role:
            if PAGES.fullmatch(path):
                return self.reply(sign_in_page(DEMO_URL), kind=HTML)
            raise Refuse(401, "Sign in first")
        is_guest = role != "owner"
        if PAGES.fullmatch(path):
            return self.send_page(is_guest)
        if path.startswith("/assets/"):
            return self.send_built_file(path.removeprefix("/assets/"))
        if path == "/api/state":
            return self.reply(self.shop.guest_state() if is_guest else self.shop.state())
        if path == "/api/projects":
            return self.send_projects(is_guest)
        if path == "/api/usage":
            usage = self.shop.guest_usage() if is_guest else self.shop.usage()
            if usage is None:
                raise Refuse(403, LOOK_ONLY)
            return self.reply(usage)
        if path == "/api/catalog":
            return self.reply(CATALOG)
        if path == "/api/guests":
            if is_guest:
                raise Refuse(403, LOOK_ONLY)
            return self.reply(self.shop.auth.guests())
        if path == "/api/setup":
            if is_guest:
                raise Refuse(403, LOOK_ONLY)
            return self.reply(self.shop.setup.view())
        if path == "/api/updates":
            if is_guest:
                raise Refuse(403, LOOK_ONLY)
            return self.reply(self.shop.updates.view())
        return self.send_project_file(path, is_guest)

    def send_page(self, is_guest):
        file = BUILT_PAGE / "index.html"
        if not file.is_file():
            raise Refuse(503, "The page hasn't been built. Run npm run build in the web folder.")
        page = file.read_bytes()
        if is_guest:
            page = page.replace(b'<html lang="en">', b'<html lang="en" data-guest>', 1)
        self.reply(page, kind=HTML)

    def send_certificate(self):
        if not LOCAL_CERTIFICATE.is_file():
            raise Refuse(503, "There's no certificate yet. Run setup.sh again.")
        self.reply(LOCAL_CERTIFICATE.read_bytes(), kind="application/x-x509-ca-cert")

    def send_built_file(self, name):
        file = BUILT_PAGE / "assets" / name
        safe = re.fullmatch(r"[\w-]+(\.[\w-]+)+", name, re.ASCII)
        if not safe or file.suffix not in BUILT_TYPES or not file.is_file():
            raise NotFound
        self.reply(file.read_bytes(), kind=BUILT_TYPES[file.suffix], cache=FOREVER)

    def send_projects(self, is_guest):
        """The page sends the rev it has, and gets a short answer if nothing has changed."""
        projects, spools = self.shop.projects, self.shop.spools()
        loaded = hashlib.md5(repr([s["loaded"] for s in spools]).encode()).hexdigest()[:8]
        rev = f"{'g' if is_guest else ''}{projects.rev}-{self.shop.library.rev}-{loaded}"
        if self.path.endswith("?rev=" + rev):
            return self.reply({"same": True})
        view = projects.guest_view(spools) if is_guest else projects.view(spools)
        return self.reply(view | {"rev": rev})

    # ── files from projects ──

    def send_project_file(self, path, is_guest):
        """
        /file/<path>          a file in the 3D Prints folder
        /save/<sha>/<name>    a saved copy of a model
        /thumb/<sha>          a model's picture
        /photo/<key>          the small copy of a picture
        """
        projects = self.shop.projects
        try:
            _, kind, rest = urllib.parse.unquote(path, errors="strict").split("/", 2)
        except ValueError:
            raise NotFound from None
        key, _, name = rest.partition("/")
        if is_guest:
            allowed = projects.guest_files(self.shop.spools())
            if not (nfc(rest) in allowed.paths if kind == "file" else key in allowed.keys):
                raise NotFound
        if kind == "file":
            return self.send_file(self.find_file(rest), rest)
        if re.fullmatch(r"[0-9a-f]{32}", key):
            if kind == "save" and name and "/" not in name:
                return self.send_file(projects.saves.saves / key, name)
            if kind == "thumb" and not name:
                return self.send_file(projects.saves.thumbs / f"{key}.png", "picture.png", FOREVER)
            if kind == "photo" and not name:
                return self.send_file(projects.pictures.file(key), "picture.jpg", FOREVER)
        raise NotFound

    def send_linked_file(self, token):
        path = self.shop.auth.linked_file(token)
        if not path:
            raise Refuse(404, "That link has expired")
        self.send_file(self.find_file(path), path)

    def find_file(self, path):
        try:
            return self.shop.projects.folder.path(path)
        except (ValueError, OSError):
            raise NotFound from None

    def send_file(self, path, name, cache="no-cache"):
        if not path.is_file():
            raise NotFound
        try:
            file = open(path, "rb")
        except OSError:
            raise Refuse(409, "That file is still in iCloud, not on the Mac running printshop") from None
        with file:
            size = os.fstat(file.fileno()).st_size
            try:
                file.read(1)  # fails here if iCloud has taken it back
            except OSError:
                raise Refuse(409, "That file is still in iCloud, not on the Mac running printshop") from None
            self.stream(file, size, Path(name).name, cache)

    def stream(self, file, size, name, cache):
        # Players ask for a video in pieces, and Safari won't play one from a server that can't do that
        wanted = None if self.headers.get("If-Range") else self.headers.get("Range")
        try:
            part = byte_range(wanted, size)
        except ValueError:
            self.send_response(416)
            self.send_header("Content-Range", f"bytes */{size}")
            self.send_header("Content-Length", "0")
            return self.end_headers()
        start, end = part or (0, size - 1)
        kind = SHOWN_TYPES.get(Path(name).suffix.lower())
        self.send_response(206 if part else 200)
        if part:
            self.send_header("Content-Range", f"bytes {start}-{end}/{size}")
        self.send_header("Accept-Ranges", "bytes")
        self.send_header("Content-Type", kind or "application/octet-stream")
        self.send_header("Content-Length", str(end - start + 1))
        where = "inline" if kind else "attachment"
        self.send_header("Content-Disposition", f"{where}; filename*=UTF-8''{urllib.parse.quote(name)}")
        self.send_header("Cache-Control", cache)
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("Content-Security-Policy", "default-src 'none'; style-src 'unsafe-inline'; img-src 'self'")
        self.end_headers()
        if self.command == "HEAD":
            return None
        file.seek(start)
        left = end - start + 1
        while left > 0 and (chunk := file.read(min(left, MB // 4))):
            self.wfile.write(chunk)
            left -= len(chunk)
        return None

    # ── changing things ──

    def do_POST(self):
        try:
            self.reply(self.answer_post(self.path.partition("?")[0]) or {"ok": True})
        except Refuse as refusal:
            self.refuse(refusal)
        except (ValueError, TypeError, AttributeError) as error:
            self.refuse(Refuse(400, str(error) or "Bad request"))
        except OSError as error:
            log("write:", repr(error))
            message = f"Couldn't make that change ({error.strerror or 'error'})"
            if error.errno in NO_ACCESS:
                message = "macOS didn't allow that change to the folder"
            self.refuse(Refuse(400, message))

    def answer_post(self, path):
        # Other websites can't send this header, so they can't make changes through the owner's browser
        if self.host not in HOSTS or self.headers.get("X-Printshop") != "1":
            raise Refuse(403, "Request refused")
        if self.has_moved:
            raise Refuse(401, f"printshop is now at https://{PUBLIC_HOST}")
        if self.is_public and self.headers.get("Origin") != f"https://{PUBLIC_HOST}":
            raise Refuse(403, "Request refused")
        if path.startswith("/api/auth/"):
            return self.sign_in(path.removeprefix("/api/auth/"))

        role = self.role()
        if role != "owner":  # every change is behind this line
            raise Refuse(403, LOOK_ONLY) if role else Refuse(401, "Sign in first")
        if path == "/api/project/upload":
            return self.upload()
        if path == "/api/order/read":
            return self.read_order()
        if path not in self.actions:
            raise NotFound
        return self.actions[path](self.read_json(LARGEST_PREVIEW if path == "/api/project/preview" else LARGEST_BODY))

    @property
    def body_length(self):
        return int(self.headers.get("Content-Length") or 0)

    def file_length(self, limit):
        length = self.body_length
        if length <= 0:
            raise Refuse(400, "That file is empty")
        if length > limit:
            raise Refuse(413, f"That file is too big. The limit is {limit // MB} MB.")
        return length

    def read_json(self, limit):
        length = self.body_length
        if not 0 <= length <= limit:
            raise Refuse(413, "Too much data")
        body = json.loads(self.rfile.read(length) or b"{}")
        if not isinstance(body, dict):
            raise ValueError("Bad request")
        return body

    def sign_in(self, step):
        auth = self.shop.auth
        if not self.is_public:
            raise Refuse(403, "Request refused")
        body = self.read_json(LARGEST_SIGN_IN)
        if step == "start":
            return {"challenge": auth.new_challenge("login")}
        if step == "add-start":
            auth.check_invite(body.get("invite"))
            return {"challenge": auth.new_challenge("add")}
        if step == "login":
            self.cookie = auth.sign_in(body)
        elif step == "add":
            self.cookie = auth.add_passkey(body)
        elif step == "guest":
            self.cookie = auth.sign_in_guest(body.get("code"))
        elif step == "out":
            self.cookie = auth.sign_out(self.headers.get("Cookie"))
        else:
            raise NotFound
        log("sign-in:", step, "ok")
        return None

    def read_order(self):
        raw = self.rfile.read(self.file_length(LARGEST_ORDER))
        with READING_ORDER:
            order = orders.read(raw)
        return self.shop.order_import.annotate(order)

    def upload(self):
        left = self.file_length(LARGEST_FILE)
        query = dict(urllib.parse.parse_qsl(self.path.partition("?")[2]))
        temporary = DATA / f".upload-{new_id()}"
        try:
            with open(temporary, "wb") as file:
                while left:
                    chunk = self.rfile.read(min(left, MB))
                    if not chunk:
                        raise ValueError("The upload was cut off")
                    file.write(chunk)
                    left -= len(chunk)
            return self.shop.projects.add_file(temporary, query.get("project"), query.get("name"))
        finally:
            temporary.unlink(missing_ok=True)


def serve(shop, port):
    handler = type("ShopHandler", (Handler,), {"shop": shop, "actions": actions_for(shop)})
    server = ThreadingHTTPServer(("0.0.0.0", port), handler)
    server.daemon_threads = True
    server.serve_forever()
