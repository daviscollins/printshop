import json
import unittest
from unittest import mock

import support
from printshop import bambu
from printshop.mqtt import Refused
from printshop.setup_wizard import Setup
from printshop.web import starter_kit

SERIAL = "22E8AJ000000000"
CODE = "12345678"
PRINTER = {"model": "P2S", "ip": "192.168.1.20", "serial": SERIAL, "code": CODE}


class SetupTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.tries = []
        self.fails = None
        self.status = None
        self.setup = Setup(self.folder, attempt=self.attempt)

    def attempt(self, ip, serial, code, pin=None):
        self.tries.append((ip, serial, code, pin))
        if self.fails:
            raise self.fails
        return "fingerprint", self.status

    def write(self, name, value):
        (self.folder / name).write_text(json.dumps(value))

    def saved(self):
        return json.loads((self.folder / "printer.json").read_text())


class MigrationTest(SetupTest):
    def test_a_new_install_has_no_printer(self):
        self.write("library.json", {"spools": [], "parts": []})
        self.setup.migrate()
        self.assertFalse((self.folder / "printer.json").exists())
        self.assertEqual(self.setup.model(), "")

    def test_a_connected_printer_keeps_its_connection_and_gets_its_model(self):
        self.write("printer.json", {"ip": "192.168.1.20", "serial": SERIAL, "code": CODE, "extra": 1})
        self.setup.migrate()
        self.assertEqual(self.saved()["model"], "P2S")
        self.assertEqual((self.saved()["code"], self.saved()["extra"]), (CODE, 1))

    def test_the_serial_number_decides(self):
        self.write("printer.json", {"ip": "192.168.1.20", "serial": "01P00A000000000", "code": CODE})
        self.setup.migrate()
        self.assertEqual(self.saved()["model"], "P1S")

    def test_a_serial_number_that_says_nothing_was_a_p2s(self):
        self.write("printer.json", {"ip": "192.168.1.20", "serial": "ZZZ000000000000", "code": CODE})
        self.setup.migrate()
        self.assertEqual(self.saved()["model"], "P2S")

    def test_a_library_without_a_printer_was_a_p2s(self):
        for name, value in (("library.json", {"spools": [{"id": "a"}]}), ("care.json", {})):
            with self.subTest(name):
                self.write(name, value)
                self.setup.migrate()
                self.assertEqual(self.saved(), {"model": "P2S"})
                (self.folder / "printer.json").unlink()
                (self.folder / name).unlink()

    def test_the_file_is_private(self):
        self.write("care.json", {})
        self.setup.migrate()
        self.assertEqual((self.folder / "printer.json").stat().st_mode & 0o777, 0o600)


class PrinterTest(SetupTest):
    def test_a_model_alone(self):
        self.assertEqual(self.setup.set_printer({"model": "P2S"}), {"saved": True, "connected": False})
        self.assertEqual(self.saved(), {"model": "P2S"})
        self.assertEqual(self.tries, [])

    def test_the_wizard_takes_an_x2d(self):
        self.assertEqual(self.setup.set_printer({"model": "X2D"}), {"saved": True, "connected": False})
        self.assertEqual(self.saved(), {"model": "X2D"})

    def test_only_what_is_offered(self):
        for model in ("X1C", "", None):
            with self.subTest(model), self.assertRaises(ValueError):
                self.setup.set_printer({"model": model})

    def test_saving_a_model_says_so(self):
        told = []
        self.setup.model_changed = lambda *given: told.append(given)
        self.setup.set_printer(PRINTER)
        self.setup.set_printer(PRINTER)
        self.assertEqual(told, [("P2S", "")])

    def test_the_picked_ams_is_saved_and_passed_on_once(self):
        told = []
        self.setup.ams_picked = lambda *given: told.append(given)
        for ams in ("AMS", "AMS", "AMS 2 Pro"):
            self.setup.set_printer({"model": "P1S", "ams": ams})
        self.assertEqual(told, [("AMS", ""), ("AMS 2 Pro", "AMS")])
        self.assertEqual(self.setup.view()["ams"], "AMS 2 Pro")
        with self.assertRaises(ValueError):
            self.setup.set_printer({"model": "P1S", "ams": "AMS lite"})

    def test_an_ams_the_new_model_cannot_take_is_dropped(self):
        self.setup.set_printer({"model": "P1S", "ams": "AMS"})
        self.setup.save("P2S", ams="AMS lite")
        self.assertEqual(self.saved()["ams"], "AMS")
        self.write("printer.json", {"model": "P1S", "ams": "AMS lite"})
        self.setup.save("P2S")
        self.assertNotIn("ams", self.saved())

    def test_connecting(self):
        self.assertEqual(self.setup.set_printer(PRINTER), {"saved": True, "connected": True})
        self.assertEqual(self.saved(), PRINTER | {"pin": "fingerprint"})

    def test_a_failed_try_keeps_the_model_and_the_old_connection(self):
        self.setup.set_printer(PRINTER)
        self.fails = Refused("The printer rejected the access code.")
        reply = self.setup.set_printer(PRINTER | {"code": "00000000"})
        self.assertEqual((reply["saved"], reply["connected"]), (True, False))
        self.assertIn("access code", reply["problem"])
        self.assertEqual(self.saved()["code"], CODE)

    def test_a_printer_that_is_off(self):
        self.fails = TimeoutError()
        self.assertIn("No status arrived", self.setup.set_printer(PRINTER)["problem"])
        self.assertEqual(self.saved(), {"model": "P2S"})

    def test_another_printers_serial_saves_nothing(self):
        with self.assertRaises(ValueError):
            self.setup.set_printer(PRINTER | {"serial": "00M00A000000000"})
        self.assertFalse((self.folder / "printer.json").exists())

    def test_a_full_status_is_handed_on_before_saving(self):
        self.status, found = {"gcode_state": "IDLE", "ams": {}}, []
        self.setup.status_found = lambda *given: found.append(given + ((self.folder / "printer.json").exists(),))
        self.setup.set_printer(PRINTER)
        self.assertEqual(found, [("P2S", SERIAL, self.status, False)])

    def test_the_wrong_model_is_never_left_picked(self):
        for picked, serial, found in (("P2S", "01P00A000000000", "P1S"), ("P1S", SERIAL, "P2S")):
            with self.subTest(picked):
                self.setup.set_printer({"model": picked})
                reply = self.setup.set_printer(PRINTER | {"model": picked, "serial": serial})
                self.assertEqual(reply, {"saved": True, "connected": False, "mismatch": found})
                self.assertEqual(self.saved(), {"model": found})
        self.assertEqual(self.tries, [])

    def test_only_addresses_at_home(self):
        for ip in ("8.8.8.8", "127.0.0.1", "169.254.1.1", "printer.local", "192.168.1", ""):
            with self.subTest(ip), self.assertRaises(ValueError):
                self.setup.set_printer(PRINTER | {"ip": ip})
        self.assertEqual(self.tries, [])

    def test_an_empty_code_keeps_the_saved_one_for_the_same_device(self):
        self.setup.set_printer(PRINTER)
        self.setup.set_printer(PRINTER | {"ip": "192.168.1.30", "code": ""})
        self.assertEqual(self.tries[-1], ("192.168.1.30", SERIAL, CODE, "fingerprint"))
        with self.assertRaises(ValueError):
            self.setup.set_printer(PRINTER | {"serial": "22E8AJ999999999", "code": ""})

    def test_secrets_never_come_back(self):
        self.setup.set_printer(PRINTER)
        self.write("bambu.json", {"token": "secret-token"})
        view = self.setup.view()
        self.assertEqual(view["connection"], {"ip": PRINTER["ip"], "serial": SERIAL, "has_code": True})
        self.assertTrue(view["signed_in"])
        for secret in (CODE, "fingerprint", "secret-token"):
            self.assertNotIn(secret, json.dumps(view))


class StarterKitTest(SetupTest):
    def test_it_waits_for_a_printer(self):
        shop = mock.Mock(setup=self.setup)
        with self.assertRaisesRegex(ValueError, "Set up your printer"):
            starter_kit(shop, {})
        shop.accessories.add_starter_kit.assert_not_called()


class BambuTest(SetupTest):
    def call(self, method, path, body=None, token=None):
        self.calls.append(path)
        if "login" in path:
            return self.reply
        return {"hits": [{}], "total": 1}

    def setUp(self):
        super().setUp()
        self.calls, self.reply = [], {"accessToken": "secret-token", "expiresIn": 90 * 86400}
        patch = mock.patch.object(bambu, "call", self.call)
        patch.start()
        self.addCleanup(patch.stop)

    def test_a_code_at_most_once_a_minute(self):
        self.setup.bambu_code({"email": "a@example.com"})
        with self.assertRaises(ValueError):
            self.setup.bambu_code({"email": "a@example.com"})
        self.assertEqual(len(self.calls), 1)

    def test_signing_in_keeps_only_the_token(self):
        asked = []
        self.setup.sync_soon = lambda: asked.append(True)
        reply = self.setup.bambu_login({"email": "a@example.com", "code": "123456"})
        self.assertEqual(reply, {"spools": 1, "days": 90})
        self.assertEqual(asked, [True])
        kept = (self.folder / "bambu.json").read_text()
        self.assertEqual(set(json.loads(kept)), {"token", "saved"})
        self.assertNotIn("example.com", kept)

    def test_authenticator_accounts_are_not_supported(self):
        self.reply = {"loginType": "tfa"}
        with self.assertRaisesRegex(ValueError, "authenticator"):
            self.setup.bambu_login({"email": "a@example.com", "code": "123456"})


if __name__ == "__main__":
    unittest.main()
