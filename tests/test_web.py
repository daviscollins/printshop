"""Starts a server of its own, with a made-up build, library and project, and asks it things."""

import http.client
import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

import support
from printshop.web import byte_range, sign_in_page

MODEL = "/file/Roller/roller.stl"
SECRET = "/file/Hidden/secret.stl"
RELEASE = {"version": "1.6.0", "date": "2027-01-04", "notes": "New", "url": ""}
ORIGIN = {"Origin": f"https://{support.PUBLIC}"}


class ByteRangeTest(unittest.TestCase):
    def test_ranges(self):
        for header, expected in {
            None: None,
            "bytes=-": None,
            "lines=1-2": None,
            "bytes=0-9": (0, 9),
            "bytes=90-": (90, 99),
            "bytes=90-500": (90, 99),
            "bytes=-10": (90, 99),
            "bytes=-500": (0, 99),
        }.items():
            self.assertEqual(byte_range(header, 100), expected, header)

    def test_outside_the_file(self):
        for header in ("bytes=100-", "bytes=9-5", "bytes=-0"):
            with self.subTest(header), self.assertRaises(ValueError):
                byte_range(header, 100)


class SignInPageTest(unittest.TestCase):
    def test_no_demo_unless_set(self):
        self.assertNotIn(b"demo?", sign_in_page(""))
        self.assertNotIn(b"<!-- demo -->", sign_in_page(""))

    def test_demo_link(self):
        self.assertIn(b'<a href="https://demo.example.test/?a&amp;&quot;">', sign_in_page('https://demo.example.test/?a&"'))


class WebTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.folder = Path(tempfile.mkdtemp())
        cls.addClassCleanup(shutil.rmtree, cls.folder)
        cls.write_files()
        with socket.socket() as s:
            s.bind(("127.0.0.1", 0))
            cls.port = s.getsockname()[1]
        environment = os.environ | {
            "DATA_DIR": str(cls.folder / "data"),
            "PRINTS_DIR": str(cls.folder / "prints"),
            "PRINTS_ON": "1",
            "PORT": str(cls.port),
            "RELEASES_API": "http://127.0.0.1:9",  # nobody there
        }
        server = subprocess.Popen(
            [sys.executable, "-B", cls.folder / "app/server.py"],
            env=environment,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        cls.addClassCleanup(server.wait)
        cls.addClassCleanup(server.terminate)
        for _ in range(200):
            try:
                if cls.get_json("/api/projects")["ready"]:
                    break
            except OSError:
                pass
            time.sleep(0.05)
        else:
            raise RuntimeError("The server didn't start")
        link = cls.post("/api/guest/new", {"name": "Pat"})[1]["url"]
        cls.guest = cls.sign_in_guest(link.split("#guest=")[1])

    @classmethod
    def write_files(cls):
        ignored = shutil.ignore_patterns("dist", "__pycache__")
        shutil.copytree(support.ROOT / "app", cls.folder / "app", ignore=ignored)
        build = cls.folder / "app/dist"
        support.write_file(build / "index.html", b'<!doctype html>\n<html lang="en">BUILT</html>')
        support.write_file(build / "assets/index-abc.js", b"ok")
        support.write_file(build / "assets/notes.txt", b"private")
        support.write_file(cls.folder / "prints/Roller/roller.stl", bytes(range(100)))
        support.write_file(cls.folder / "prints/Hidden/secret.stl", b"secret")
        support.write_file(cls.folder / "prints/Hidden/project.json", b'{"secret": true}')
        (cls.folder / "data").mkdir()
        support.write_file(build / "version.json", b'{"version": "1.5.0", "release": true}')
        support.write_file(build / "assets/version.json", b"{}")
        found = {"tried": time.time(), "worked": time.time() - 60, "failures": 1, "releases": [RELEASE]}
        support.write_file(cls.folder / "data/updates.json", json.dumps(found).encode())

    @classmethod
    def request(cls, method, path, body=None, headers=None, host="localhost"):
        connection = http.client.HTTPConnection("127.0.0.1", cls.port, timeout=5)
        try:
            connection.request(method, path, body, {"Host": host} | (headers or {}))
            response = connection.getresponse()
            return response.status, response.read(), response.headers
        finally:
            connection.close()

    @classmethod
    def get(cls, path, **options):
        return cls.request("GET", path, **options)

    @classmethod
    def get_json(cls, path, **options):
        return json.loads(cls.get(path, **options)[1])

    @classmethod
    def post(cls, path, body, headers=None, **options):
        headers = {"X-Printshop": "1"} | (headers or {})
        status, reply, _ = cls.request("POST", path, json.dumps(body), headers, **options)
        return status, json.loads(reply)

    @classmethod
    def sign_in_guest(cls, code):
        headers = {"X-Printshop": "1"} | ORIGIN
        body = json.dumps({"code": code})
        reply = cls.request("POST", "/api/auth/guest", body, headers, support.PUBLIC)
        return {"Cookie": reply[2]["Set-Cookie"].split(";")[0]}

    def as_guest(self, path):
        return self.get(path, headers=self.guest, host=support.PUBLIC)

    def test_guests_cannot_add_or_change_a_printer(self):
        for printer in ("new", "first"):
            body = {"printer": printer, "model": "A1", "ams": "AMS lite"}
            status = self.request("POST", "/api/setup/printer", json.dumps(body).encode(), self.guest | {"X-Printshop": "1"}, support.PUBLIC)[0]
            self.assertIn(status, (401, 403))
        for path in ("name", "remove", "hours"):
            body = json.dumps({"printer": "first", "name": "Mine", "hours": "5"}).encode()
            headers = self.guest | {"X-Printshop": "1"} | ORIGIN
            self.assertEqual(self.request("POST", f"/api/setup/printer/{path}", body, headers, support.PUBLIC)[0], 403)

    def test_hours_from_the_printers_screen(self):
        self.assertEqual(self.post("/api/setup/printer/hours", {"hours": "5"})[0], 400)  # there's no printer yet
        self.post("/api/setup/printer", {"model": "P2S", "ams": "AMS 2 Pro"})
        self.addCleanup(self.post, "/api/setup/printer/remove", {"printer": "first"})
        self.assertEqual(self.post("/api/setup/printer/hours", {"hours": "1 234,5"}), (200, {"saved": True}))
        self.addCleanup(self.post, "/api/setup/printer/hours", {"hours": ""})
        care = self.get_json("/api/state")["printers"][0]["care"]
        self.assertEqual((care["hours"], care["reading"]["hours"]), (1234.5, 1234.5))
        status, reply = self.post("/api/setup/printer/hours", {"hours": "1,234"})
        self.assertEqual((status, "Leave out the comma" in reply["error"]), (400, True))
        seen = json.loads(self.as_guest("/api/state")[1])["printers"][0]["care"]
        self.assertEqual((seen["hours"], list(seen["reading"]), "known" in seen), (1234.5, ["at"], False))

    def test_guests_dont_hear_that_past_prints_are_being_read(self):
        self.assertIs(self.get_json("/api/state")["cloud"]["reading"], False)
        self.assertIs(json.loads(self.as_guest("/api/state")[1])["cloud"]["reading"], False)

    def test_guests_get_the_edge_but_no_prices(self):
        settings = json.loads(self.as_guest("/api/state")[1])["settings"]
        self.assertEqual(settings, {"cost": False, "kg_price": None, "edge_g": 30, "hide_usage": False})

    def test_guests_see_usage_without_costs_unless_its_hidden(self):
        self.post("/api/settings", {"cost": True, "kg_price": 20})
        spool = self.post("/api/spool", {"line": "PLA Basic", "color": "Used", "left": 500})[1]["id"]
        self.post("/api/use", {"id": spool, "grams": 50})
        line = next(x for x in self.get_json("/api/usage")["lines"] if x["spool"] == spool)
        self.assertEqual((line["grams"], line["color"], line["cost"]), (50, "Used", 1))
        seen = json.loads(self.as_guest("/api/usage")[1])["lines"]
        self.assertTrue(seen)
        self.assertFalse(any("cost" in x for x in seen))
        self.post("/api/settings", {"hide_usage": True})
        self.addCleanup(self.post, "/api/settings", {"hide_usage": False, "cost": False, "kg_price": ""})
        self.assertEqual(self.as_guest("/api/usage")[0], 403)
        self.assertEqual(self.get("/api/usage")[0], 200)

    def test_only_the_owner_finishes_a_spool(self):
        spool = self.post("/api/spool", {"line": "PLA Basic", "color": "Only one", "left": 5})[1]["id"]
        for path in ("/api/spool/finish", "/api/spool/reopen"):
            status, _ = self.post(path, {"id": spool}, headers=self.guest | ORIGIN, host=support.PUBLIC)
            self.assertEqual(status, 403)
        self.assertEqual(self.post("/api/spool/finish", {"id": spool}), (200, {"more": 0, "coming": 0}))
        self.assertEqual(self.post("/api/spool/reopen", {"id": spool})[0], 200)

    # ── the page ──

    def test_the_owner_gets_the_built_page(self):
        for path in ("/", "/usage", "/equipment", "/projects", "/projects/floppy-eggs", "/projects?x=1"):
            status, body, headers = self.get(path)
            self.assertEqual((status, headers["Cache-Control"]), (200, "no-store"), path)
            self.assertIn(b"BUILT", body)

    def test_without_a_build(self):
        page, aside = self.folder / "app/dist/index.html", self.folder / "app/dist/aside"
        page.rename(aside)
        try:
            status, body, _ = self.get("/")
        finally:
            aside.rename(page)
        self.assertEqual(status, 503)
        self.assertIn(b"npm run build", body)

    def test_built_files(self):
        status, body, headers = self.get("/assets/index-abc.js")
        self.assertEqual((status, body), (200, b"ok"))
        self.assertTrue(headers["Content-Type"].startswith("text/javascript"))
        self.assertIn("immutable", headers["Cache-Control"])

    def test_nothing_else_is_served(self):
        for path in (
            "/assets/notes.txt",
            "/assets/missing.js",
            "/assets/",
            "/assets/../index.html",
            "/assets/../../server.py",
            "/assets/..%2f..%2fserver.py",
            "/assets//etc/hosts",
            "/assets/.js",
            "/file/../data/auth.json",
            "/file/%2e%2e/data/auth.json",
            "/save/x/y",
            "/unknown",
            "/equipment/x",
            "/projects/a/b",
        ):
            self.assertEqual(self.get(path)[0], 404, path)

    def test_part_of_a_file(self):
        status, body, headers = self.get(MODEL, headers={"Range": "bytes=10-19"})
        self.assertEqual((status, body), (206, bytes(range(10, 20))))
        self.assertEqual(headers["Content-Range"], "bytes 10-19/100")
        self.assertEqual(self.get(MODEL, headers={"Range": "bytes=100-"})[0], 416)

    # ── who may do what ──

    def test_strangers_only_get_the_sign_in_page(self):
        for path in ("/assets/index-abc.js", "/api/state", "/api/projects", MODEL):
            self.assertEqual(self.get(path, host=support.PUBLIC)[0], 401, path)
        for path in ("/", "/projects/floppy-eggs"):
            status, body, _ = self.get(path, host=support.PUBLIC)
            self.assertEqual(status, 200, path)
            self.assertNotIn(b"BUILT", body)
        self.assertEqual(self.post("/api/low", {"low": 1}, ORIGIN, host=support.PUBLIC)[0], 401)

    def test_other_websites_cannot_get_in(self):
        self.assertEqual(self.get("/api/state", host="evil.example")[0], 403)
        self.assertEqual(self.request("POST", "/api/low", '{"low": 1}')[0], 403)
        self.assertEqual(self.post("/api/low", {"low": 1}, {"Origin": "https://evil"}, host=support.PUBLIC)[0], 403)

    def test_setup_is_for_the_owner(self):
        self.assertEqual(self.post("/api/setup/printer", {"model": "P2S"})[1], {"saved": True, "connected": False, "printer": "first"})
        (desk,) = self.get_json("/api/state")["printers"]
        self.assertEqual((desk["model"], desk["printer"]), ("P2S", {"status": "off"}))  # picked, not connected
        self.assertEqual(self.get_json("/api/setup")["printers"][0]["model"], "P2S")
        self.assertEqual(self.post("/api/care", {"task": "xy", "printer": "gone"})[0], 400)
        self.assertEqual(self.post("/api/care", {"task": "xy"})[0], 200)
        self.assertEqual(self.as_guest("/api/setup")[0], 403)
        self.assertEqual(json.loads(self.as_guest("/api/state")[1])["printers"][0]["model"], "P2S")

    def test_only_the_owner_hears_about_updates(self):
        update = self.get_json("/api/state")["update"]
        self.assertEqual((update["version"], update["release"], update["newest"]), ("1.5.0", True, "1.6.0"))
        self.assertEqual(self.get_json("/api/updates")["releases"], [RELEASE | {"big": False}])
        seen = json.loads(self.as_guest("/api/state")[1])
        self.assertNotIn("update", seen)
        self.assertNotIn("check_updates", seen["settings"])
        self.assertEqual(self.as_guest("/api/updates")[0], 403)
        self.assertEqual(self.get("/api/updates", host=support.PUBLIC)[0], 401)
        for path in ("/api/updates/check", "/api/updates/seen", "/api/updates/install"):
            body = {"version": "1.6.0"}
            self.assertEqual(self.post(path, body, ORIGIN | self.guest, host=support.PUBLIC)[0], 403)
            self.assertEqual(self.post(path, body, ORIGIN, host=support.PUBLIC)[0], 401)

    def test_a_check_that_fails_says_so(self):
        status, reply = self.post("/api/updates/check", {})
        self.assertEqual((status, "GitHub" in reply["error"]), (502, True))

    def test_installing_where_setup_didnt_allow_it(self):
        status, reply = self.post("/api/updates/install", {"version": "1.6.0"})
        self.assertEqual((status, reply["error"]), (409, "This can't be installed from the page"))

    def test_the_notice_can_be_put_away(self):
        self.assertEqual(self.post("/api/updates/seen", {"version": "1.6.0"})[0], 200)
        self.assertFalse(self.get_json("/api/state")["update"]["notice"])
        self.assertEqual(self.post("/api/updates/seen", {"version": "7.0.0"})[0], 400)

    def test_the_version_file_cant_be_fetched(self):
        for path in ("/version.json", "/assets/version.json", "/assets/../version.json", "/assets/%2e%2e/version.json"):
            self.assertEqual(self.get(path)[0], 404, path)

    def test_guests_can_look(self):
        self.assertIn(b"data-guest", self.as_guest("/")[1])
        self.assertEqual(self.as_guest(MODEL)[0], 200)
        projects = json.loads(self.as_guest("/api/projects")[1])["projects"]
        self.assertEqual([p["id"] for p in projects], ["Roller"])

    def test_guests_see_no_secrets_and_change_nothing(self):
        self.post("/api/spool", {"line": "PLA Basic", "note": "Order US123", "price": 20})
        spool = json.loads(self.as_guest("/api/state")[1])["spools"][0]
        self.assertEqual((spool["note"], spool["price"]), ("", None))
        self.assertEqual(self.get(SECRET)[0], 200)
        self.assertEqual(self.as_guest(SECRET)[0], 404)
        self.assertEqual(self.as_guest("/api/guests")[0], 403)
        self.assertEqual(self.post("/api/low", {"low": 1}, ORIGIN | self.guest, host=support.PUBLIC)[0], 403)
        rename = {"path": "Roller/roller.stl", "name": "mine"}
        self.assertEqual(self.post("/api/project/piece", rename, ORIGIN | self.guest, host=support.PUBLIC)[0], 403)

    def test_guests_see_a_spools_look_but_not_the_list_of_them(self):
        self.post("/api/spool", {"line": "PLA Matte", "color": "Looks", "look": {"split": True}})
        owner = self.get_json("/api/state")
        guest = json.loads(self.as_guest("/api/state")[1])
        self.assertEqual(owner["looks"]["|pla matte|looks"], {"split": True})
        self.assertNotIn("looks", guest)
        self.assertEqual([s["look"] for s in guest["spools"] if s["color"] == "Looks"], [{"split": True}])

    def test_a_link_opens_one_file_without_signing_in(self):
        url = self.post("/api/project/link", {"path": "Roller/roller.stl"})[1]["url"]
        self.assertEqual(self.get(url, host=support.PUBLIC)[0], 200)
        self.assertEqual(self.get("/get/wrong/roller.stl", host=support.PUBLIC)[0], 404)

    # ── changes ──

    def test_uploading(self):
        path = "/api/project/upload?project=Roller&name=new.stl"
        status, reply, _ = self.request("POST", path, b"solid new", {"X-Printshop": "1"})
        self.assertEqual((status, json.loads(reply)), (200, {"name": "new.stl"}))
        self.assertEqual(self.get("/file/Roller/new.stl")[1], b"solid new")
        self.assertEqual(list((self.folder / "data").glob(".upload*")), [])

    def test_bad_requests(self):
        self.assertEqual(self.post("/api/low", {"low": -1})[0], 400)
        self.assertEqual(self.post("/api/low", [1])[0], 400)
        self.assertEqual(self.post("/api/low", {"low": "x" * 200_000})[0], 413)
        self.assertEqual(self.post("/api/unknown", {})[0], 404)

    def test_nothing_new(self):
        rev = self.get_json("/api/projects")["rev"]
        self.assertEqual(self.get_json(f"/api/projects?rev={rev}"), {"same": True})

    def test_no_certificate_with_a_public_address(self):
        self.assertFalse(self.get_json("/api/state")["local_https"])
        for path in ("/https", "/printshop-local.crt"):
            self.assertEqual(self.get(path)[0], 404, path)


class LocalHttpsTest(unittest.TestCase):
    """A server at home, without a public address."""

    ask = WebTest.request.__func__

    @classmethod
    def setUpClass(cls):
        folder = Path(tempfile.mkdtemp())
        cls.addClassCleanup(shutil.rmtree, folder)
        cls.certificate = folder / "printshop-local.crt"
        with socket.socket() as s:
            s.bind(("127.0.0.1", 0))
            cls.port = s.getsockname()[1]
        changes = {"DATA_DIR": str(folder), "PRINTS_ON": "0", "PORT": str(cls.port), "PUBLIC_HOST": "", "LOCAL_HTTPS": "1"}
        server = subprocess.Popen(
            [sys.executable, "-B", support.ROOT / "app/server.py"],
            env=os.environ | changes,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        cls.addClassCleanup(server.wait)
        cls.addClassCleanup(server.terminate)
        for _ in range(200):
            try:
                cls.ask(cls, "GET", "/api/ping")
                return
            except OSError:
                time.sleep(0.05)
        raise RuntimeError("The server didn't start")

    def get(self, path):
        return self.ask("GET", path, host="printshop.local")

    def test_a_device_can_get_the_certificate(self):
        self.assertTrue(json.loads(self.get("/api/state")[1])["local_https"])
        self.assertIn(b"/printshop-local.crt", self.get("/https")[1])
        self.assertEqual(self.get("/printshop-local.crt")[0], 503)
        self.certificate.write_bytes(b"certificate")
        status, body, headers = self.get("/printshop-local.crt")
        self.assertEqual((status, body), (200, b"certificate"))
        self.assertEqual(headers["Content-Type"], "application/x-x509-ca-cert")
