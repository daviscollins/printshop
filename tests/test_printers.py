import json
import threading
import time
from unittest import mock

import support
from printshop import printer, web
from printshop.in_use import put_on, save_uses, used
from printshop.library import new_spool, tray_key
from printshop.printers import FIRST_ID, PrinterFile, Printers, maker

ONE = {key: value for key, value in support.SEVERAL.items() if key != "more"}
A, B = "A" * 32, "B" * 32


class PrinterFileTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.file = PrinterFile(self.folder)

    def write(self, value):
        support.write_data(self.folder, printer=value)

    def saved(self):
        return json.loads((self.folder / "printer.json").read_text())

    def test_a_file_from_before_is_one_printer(self):
        self.write(ONE)
        self.assertEqual(self.file.all(), [ONE | {"id": FIRST_ID, "name": "P2S"}])
        self.file.change(FIRST_ID, lambda saved: saved | {"ip": "192.168.1.30"})
        self.assertEqual(self.saved(), ONE | {"ip": "192.168.1.30"})  # nothing else is added or lost

    def test_there_is_none_to_begin_with(self):
        self.assertEqual(self.file.all(), [])
        for odd in ([], "odd", {"more": "odd"}, {"more": [1, {}]}):
            with self.subTest(odd):
                self.write(odd)
                self.assertEqual(self.file.all(), [])

    def test_the_first_ones_fields_stay_where_an_older_version_reads_them(self):
        self.write(ONE)
        self.file.change("b2", lambda saved: saved | {"model": "P1S", "code": "2"})
        self.assertEqual(self.saved(), ONE | {"more": [{"id": "b2", "model": "P1S", "code": "2"}]})
        self.assertEqual((self.folder / "printer.json").stat().st_mode & 0o777, 0o600)

    def test_changing_one_leaves_the_others(self):
        self.write(support.SEVERAL)
        self.file.change("b2", lambda saved: saved | {"ip": "192.168.1.31"})
        self.file.change(FIRST_ID, lambda saved: saved | {"pin": "new"})
        first, second, third = self.file.all()
        self.assertEqual((first["pin"], first["extra"], second["ip"]), ("new", 1, "192.168.1.31"))
        self.assertEqual(third, support.SEVERAL["more"][1])

    def test_who_made_a_print(self):
        listed = [{"id": FIRST_ID, "model": "P2S"}, {"id": "b2", "model": "P1S"}, {"id": "c3", "model": "P1S"}]
        for print_, expected in (
            ({}, FIRST_ID),  # from before there were models
            ({"model": "P1S"}, "b2"),  # from before there were several
            ({"model": "P1S", "printer": "c3"}, "c3"),
            ({"model": "P1S", "printer": "gone"}, "gone"),  # it was removed
            ({"model": "A1", "printer": "gone"}, "gone"),
        ):
            with self.subTest(print_):
                self.assertEqual(maker(listed, print_), expected)


class FollowingTest(support.TestInFolder):
    """Followers with stand-ins for the connections, which stay open until they're closed."""

    def setUp(self):
        super().setUp()
        support.write_data(self.folder, printer=support.SEVERAL)
        self.opened = opened = []

        class Connection:
            def __init__(self, ip, serial, code, pin=None):
                self.serial, self.pin, self.fingerprint = serial, pin, f"found-{serial[-1]}"
                self.socket, self.closed = mock.Mock(), threading.Event()
                opened.append(self)

            def request_status(self):
                pass

            def next_report(self):
                self.closed.wait(0.01)

            ping = request_status

            def close(self):
                self.closed.set()

        patch = mock.patch.object(printer, "PrinterConnection", Connection)
        patch.start()
        self.addCleanup(patch.stop)
        care = mock.Mock()
        self.printers = Printers(self.folder, lambda i: printer.Printer(self.folder, None, None, None, care, None, i))
        self.addCleanup(lambda: [follower.stop() for follower in self.printers.followers.values()])
        self.printers.refresh()

    def wait_for(self, condition):
        end = time.time() + 5
        while not condition():
            self.assertLess(time.time(), end, "it never happened")
            time.sleep(0.01)

    def open_ones(self):
        return sorted(connection.serial[-1] for connection in self.opened if not connection.closed.is_set())

    def test_each_connected_printer_is_followed(self):
        self.wait_for(lambda: self.open_ones() == ["0", "1", "2"])

    def test_saving_one_leaves_the_others_connected(self):
        self.wait_for(lambda: len(self.opened) == 3)
        first = next(c for c in self.opened if c.serial.endswith("0"))
        self.printers.file.change("b2", lambda saved: saved | {"ip": "192.168.1.31"})
        self.printers.saved("b2")
        self.wait_for(lambda: len(self.opened) == 4 and self.open_ones() == ["0", "1", "2"])
        self.assertFalse(first.closed.is_set())
        self.assertTrue(self.opened[3].serial.endswith("1"))

    def test_a_name_is_no_reason_to_connect_again(self):
        self.wait_for(lambda: len(self.opened) == 3)
        self.printers.file.change("b2", lambda saved: saved | {"name": "Shed"})
        time.sleep(0.1)
        self.assertEqual(len(self.opened), 3)

    def test_one_that_is_gone_is_no_longer_followed(self):
        self.wait_for(lambda: len(self.opened) == 3)
        support.write_data(self.folder, printer=support.SEVERAL | {"more": support.SEVERAL["more"][:1]})
        self.printers.refresh()
        self.wait_for(lambda: self.open_ones() == ["0", "1"])
        self.assertEqual(set(self.printers.followers), {FIRST_ID, "b2"})

    def test_a_new_fingerprint_is_saved_to_its_own_printer(self):
        self.printers.file.change("c3", lambda saved: {k: v for k, v in saved.items() if k != "pin"})
        self.printers.saved("c3")
        self.wait_for(lambda: self.printers.file.get("c3").get("pin") == "found-2")
        self.assertEqual([p["pin"] for p in self.printers.file.all()], ["pin-1", "pin-2", "found-2"])


class TwoPrintersTest(support.TestInFolder):
    """What two printers report at once, and what comes of it."""

    def setUp(self):
        super().setUp()
        support.write_data(self.folder, printer=support.SEVERAL)
        self.all = support.Shopful(self.folder)

    def desk(self, printer_id, state=None):
        return next(d for d in (state or self.all.shop.state())["printers"] if d["id"] == printer_id)

    def slot(self, printer_id, n):
        return self.desk(printer_id)["printer"]["units"][0]["slots"][n]

    def test_each_uses_only_its_own_spool_from_the_same_slot(self):
        job = {"gcode_state": "RUNNING", "subtask_name": "ears", "now": 1}
        self.all.say(FIRST_ID, support.ams_report(support.tagged(1, A), subtask_id="1", **job))
        self.all.say("b2", support.ams_report(support.tagged(1, B), subtask_id="2", **job))
        for left in (70, 60):
            self.all.say(FIRST_ID, support.ams_report(support.tagged(1, A, left), subtask_id="1", **job))
            self.all.say("b2", support.ams_report(support.tagged(1, B), subtask_id="2", **job))
        self.assertEqual((self.all.spool(A)["left"], self.all.spool(B)["left"]), (600, 800))
        log = self.all.projects.prints.copy()
        self.assertEqual([(p["printer"], bool(p["ended"])) for p in log], [(FIRST_ID, False), ("b2", False)])
        self.assertEqual([p["fed"] for p in log], [[self.all.spool(A)["id"]], [self.all.spool(B)["id"]]])
        done = job | {"gcode_state": "FINISH"}
        self.all.say("b2", support.ams_report(support.tagged(1, B), subtask_id="2", **done))
        self.assertEqual(self.desk("b2")["last"]["result"], "finished")
        self.assertIsNone(self.desk(FIRST_ID)["last"])
        self.assertTrue(self.all.shown(A)["in_print"])
        self.assertFalse(self.all.shown(B)["in_print"])

    def test_a_slot_emptied_on_one_is_nothing_to_the_other(self):
        job = {"gcode_state": "RUNNING", "subtask_name": "ears", "now": 1}
        self.all.say(FIRST_ID, support.ams_report(support.tagged(1, A, 2), subtask_id="1", **job))
        self.all.say("b2", support.ams_report(support.tagged(1, B), subtask_id="2", **job))
        before = self.all.spool(A).copy()
        self.all.say("b2", support.ams_report({"id": "1"}, subtask_id="2", **job))
        self.assertEqual(self.all.spool(A), before)
        self.assertTrue(self.all.shown(A)["in_print"])
        self.assertEqual(self.all.shown(B)["loaded"], "")

    def test_a_loaded_spool_says_which_printer_only_if_there_are_several(self):
        self.all.say("b2", support.ams_report(support.tagged(1, B)))
        shown = self.all.shown(B)
        self.assertEqual((shown["loaded"], shown["loaded_in"]), ("P2S 2, AMS 2 Pro slot 2", "b2"))
        support.write_data(self.folder, printer=ONE)
        self.all.printers.refresh()
        self.all.say(FIRST_ID, support.ams_report(support.tagged(1, B)))
        self.assertEqual(self.all.shown(B)["loaded"], "AMS 2 Pro slot 2")

    def test_a_spool_moved_while_the_first_printer_is_off(self):
        old = support.ams_report(support.tagged(0, A))
        with mock.patch.object(printer.time, "time", lambda: 1000):
            self.all.say(FIRST_ID, old)
        with mock.patch.object(printer.time, "time", lambda: 2000):
            self.all.say("b2", support.ams_report(support.tagged(2, A, 50)))
        self.assertEqual((self.slot(FIRST_ID, 0)["spool"], self.all.shown(A)["loaded_in"]), (None, "b2"))
        with mock.patch.object(printer.time, "time", lambda: 3000):
            self.all.say(FIRST_ID, support.ams_report(support.tagged(0, A, 50)))  # what it said before, once more
        self.assertEqual((self.slot(FIRST_ID, 0)["spool"], self.all.shown(A)["loaded_in"]), (None, "b2"))
        self.assertEqual(self.all.spool(A)["left"], 500)
        self.assertEqual(len(self.all.library.spools), 1)

    def test_a_finished_spool_is_only_gone_when_its_own_printer_says_so(self):
        self.all.say(FIRST_ID, support.ams_report(support.tagged(0, A, 10)))
        self.all.library.finish({"id": self.all.spool(A)["id"]})
        self.all.say("b2", support.ams_report(support.tagged(0, B)))
        self.all.say(FIRST_ID, support.ams_report(support.tagged(0, A, 10)))
        self.assertEqual(self.all.spool(A)["state"], "finished")
        self.all.say("b2", support.ams_report(support.tagged(0, A, 10)))  # it was put in the other one
        self.assertEqual(self.all.spool(A)["state"], "open")

    def test_guests_get_nothing_that_is_the_owners_from_any_printer(self):
        for printer_id, name in ((FIRST_ID, "Hidden one"), ("b2", "Hidden two"), ("c3", "Hidden three")):
            job = {"gcode_state": "RUNNING", "subtask_name": name, "subtask_id": name}
            self.all.say(printer_id, support.ams_report(support.tagged(0, printer_id.upper().ljust(32, "0")), **job))
            self.all.printers.of(printer_id).error = f"No answer from 192.168.1.2 ({name})"
        guest = self.all.shop.guest_state()
        text = json.dumps(guest)
        self.assertEqual(len(guest["printers"]), 3)
        secrets = ["Hidden", "192.168", "seen_in", "found", "pin-", "22E8AJ", "01P00A", "11111111", "22222222", "33333333"]
        for secret in secrets:
            self.assertNotIn(secret, text)
        self.assertNotIn("22222222", json.dumps(self.all.shop.state()))

    def test_upkeep_and_hours_are_each_printers_own(self):
        now = time.time()
        logged = [
            {"name": name, "model": model, "started": now - 9000, "ended": now - 9000 + hours * 3600, "result": "finished"}
            | {"id": name, "job": name, "used": {}} | more
            for name, model, hours, more in (
                ("old", "P2S", 1, {}),
                ("second", "P2S", 2, {"printer": "b2"}),
                ("attic", "P1S", 2.4, {"printer": "c3"}),
            )
        ]
        self.all.projects.prints.prints[:] = logged
        self.assertEqual([d["care"]["hours"] for d in self.all.shop.state()["printers"]], [1, 2, 2.4])
        self.all.care.mark({"task": "xy"}, "P2S", "b2")
        done = [next(t["last"] for t in d["care"]["tasks"] if t["id"] == "xy") for d in self.all.shop.state()["printers"][:2]]
        self.assertEqual((done[0], done[1] > 0), (0, True))
        self.assertNotIn("xy", self.all.care.data["done"])

    def test_a_change_of_model_or_a_counter_is_one_printers(self):
        care = self.all.care
        for printer_id in (FIRST_ID, "b2"):
            care.use("P2S", printer_id)
            care.mark({"task": "xy"}, "P2S", printer_id)
        care.use("A1", "b2")
        care.record_counters([{"id": "ls", "info": "9"}], "b2")
        self.assertIn("xy", care.data["done"])
        self.assertNotIn("printer", care.data)
        self.assertEqual(care.data["printers"]["b2"]["done"], {})
        care.use("P2S", "b2")
        self.assertIn("xy", care.data["printers"]["b2"]["done"])

    def test_the_accounts_prints_go_to_the_printer_that_made_them(self):
        base = {"start": 1000, "end": 4600, "ok": True, "grams": 0, "mm": 0, "name": "", "split": []}
        serials = ["22E8AJ000000000", "22E8AJ000000001", "22E8AJ999999999", "01P00A000000002", ""]
        self.all.care.history = {str(n): base | {"serial": serial} for n, serial in enumerate(serials)}
        self.assertEqual([d["care"]["prints"] for d in self.all.shop.state()["printers"]], [1, 1, 1])
        for printer_id in (FIRST_ID, "b2"):  # not connected, so the serial numbers say less
            self.all.setup.printers.change(printer_id, lambda saved: {"model": "P2S"})
        self.assertEqual([d["care"]["prints"] for d in self.all.shop.state()["printers"]], [4, 0, 1])


class UpgradeTest(support.TestInFolder):
    """A data folder the last release left, with one printer in the middle of a print."""

    def test_everything_goes_on_as_the_first_printers(self):
        now = time.time()
        spools = [support_spool("x") | {"rfid": A, "left": 800}, support_spool("y"), support_spool("z") | {"state": "finished"}]
        running = {"id": "p1", "name": "ears", "job": "1", "model": "P2S", "started": now - 60, "ended": None, "result": ""}
        picked = tray_key(printer.parse_tray({"id": "1", "tray_type": "PLA"}, True))
        files = {
            "printer": ONE,
            "library": {"version": 2, "low": 200, "slots": {"0-1": "y"}, "slot_tray": {"0-1": picked}, "spools": spools},
            "care": {"model": "P2S", "done": {"xy": {"at": now - 9}}, "since": 5, "dryer": True},
            "prints": [running],
        }
        support.write_data(self.folder, **files)
        before = {path.name: path.read_bytes() for path in self.folder.glob("*.json")}
        everything = support.Shopful(self.folder)
        (desk,) = everything.shop.state()["printers"]
        self.assertEqual((desk["id"], desk["name"], desk["model"], desk["last"]), (FIRST_ID, "P2S", "P2S", None))
        self.assertEqual(before, {path.name: path.read_bytes() for path in self.folder.glob("*.json")})
        self.assertTrue(everything.care.has_dryer())
        done = support.ams_report(support.tagged(0, A), {"id": "1", "tray_type": "PLA"}, subtask_name="ears", subtask_id="1")
        everything.say(FIRST_ID, done | {"gcode_state": "RUNNING"})
        self.assertEqual({s["id"]: s["loaded"] for s in everything.shop.state()["spools"]}, {"x": "AMS 2 Pro slot 1", "y": "AMS 2 Pro slot 2", "z": ""})
        everything.say(FIRST_ID, done | {"gcode_state": "FINISH"})
        (print_,) = everything.projects.prints.copy()
        self.assertEqual((print_["id"], print_["result"]), ("p1", "finished"))


class WhichPrinterTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        support.write_data(self.folder, printer=ONE)
        self.all = support.Shopful(self.folder)

    def test_the_only_one_need_not_be_named(self):
        self.assertEqual(self.all.setup.which({}), FIRST_ID)
        with self.assertRaisesRegex(ValueError, "no longer"):
            self.all.setup.which({"printer": "b2"})

    def test_it_is_never_guessed(self):
        support.write_data(self.folder, printer=support.SEVERAL)
        self.assertEqual(self.all.setup.which({"printer": "b2"}), "b2")
        with self.assertRaisesRegex(ValueError, "Pick a printer"):
            self.all.setup.which({})

    def test_a_slot_picked_by_hand_is_on_that_printer(self):
        support.write_data(self.folder, printer=support.SEVERAL)
        for spool_id in "xy":
            self.all.library.spools.append(support_spool(spool_id))
        self.all.library.assign_slot("0-1", "x", None)
        self.all.library.assign_slot("0-1", "y", None, "b2")
        self.assertEqual(self.all.library.data["slots"], {"0-1": "x", "b2/0-1": "y"})
        self.all.library.assign_slot("0-3", "x", None, "b2")  # moved
        self.assertEqual(self.all.library.data["slots"], {"b2/0-1": "y", "b2/0-3": "x"})


def support_spool(spool_id):
    return new_spool(line="PLA Basic", type="PLA") | {"id": spool_id}


class Adding(support.TestInFolder):
    def setUp(self):
        super().setUp()
        support.write_data(self.folder, printer=ONE)
        self.all = support.Shopful(self.folder)
        self.setup = self.all.setup
        self.setup.attempt = lambda *_: ("new-pin", None)
        self.first = self.setup.saved()

    def add(self, **body):
        return self.setup.set_printer({"printer": "new", "model": "P1S"} | body)

    def names(self):
        return [p["name"] for p in self.setup.view()["printers"]]


class AddingTest(Adding):
    def test_the_first_is_left_alone(self):
        reply = self.add(ip="192.168.1.21", serial="01P00A000000002", code="22222222")
        self.assertEqual((reply["connected"], self.setup.saved()), (True, self.first))
        self.assertEqual(self.setup.saved(reply["printer"])["code"], "22222222")
        self.assertIn(reply["printer"], self.all.printers.followers)

    def test_two_of_a_kind_are_told_apart(self):
        second = self.add(model="P2S")["printer"]
        self.add(model="P2S")
        self.assertEqual(self.names(), ["P2S", "P2S 2", "P2S 3"])
        self.setup.set_printer({"printer": second, "model": "P1S"})
        self.assertEqual(self.names(), ["P2S", "P1S", "P2S 3"])
        self.setup.printers.change(second, lambda saved: saved | {"name": "Shed"})
        self.setup.set_printer({"printer": second, "model": "P2S"})
        self.assertEqual(self.names(), ["P2S", "Shed", "P2S 3"])

    def test_one_that_is_already_set_up_is_refused_by_name(self):
        with self.assertRaisesRegex(ValueError, "That's your P2S, which is already set up"):
            self.add(model="P2S", ip="192.168.1.20", serial=ONE["serial"], code="1")
        self.assertEqual(self.names(), ["P2S"])

    def test_another_model_than_was_picked(self):
        reply = self.add(model="P1S", ip="192.168.1.21", serial="22E8AJ000000001", code="1")
        self.assertEqual((reply["mismatch"], self.names(), self.setup.saved()), ("P2S", ["P2S", "P2S 2"], self.first))

    def test_trying_again_does_not_add_another(self):
        self.setup.attempt = mock.Mock(side_effect=TimeoutError)
        connection = {"ip": "192.168.1.21", "serial": "01P00A000000002", "code": "22222222"}
        reply = self.add(**connection)
        self.assertIn("problem", reply)
        self.setup.attempt = lambda *_: ("new-pin", None)
        self.assertTrue(self.add(**connection | {"printer": reply["printer"]})["connected"])
        self.assertEqual(len(self.names()), 2)


class HoursTest(Adding):
    """The hours already on a printer, as typed in Settings."""

    ATTIC = {"ip": "192.168.1.21", "serial": "01P00A000000002", "code": "22222222"}

    def type(self, hours, printer=FIRST_ID, **more):
        return web.set_hours(self.all.shop, {"printer": printer, "hours": hours} | more)

    def hours(self):
        return {d["id"]: d["care"]["hours"] for d in self.all.shop.state()["printers"]}

    def print_(self, hours):
        start = time.time() - 9 * 3600
        self.all.projects.prints.prints.append(
            {"id": "x", "name": "x", "job": "1", "model": "P2S", "started": start, "ended": start + hours * 3600}
            | {"result": "finished", "used": {}}
        )

    def test_typing_and_clearing(self):
        self.print_(2)
        self.assertEqual(self.type("968 h"), {"saved": True})
        self.assertEqual(self.hours(), {FIRST_ID: 968})
        for refused in ("x", "1,234", None):
            with self.subTest(refused), self.assertRaises(ValueError):
                self.type(refused)
        self.assertEqual(self.hours(), {FIRST_ID: 968})
        self.assertEqual(self.type(""), {"saved": True})
        self.assertEqual(self.hours(), {FIRST_ID: 2})

    def test_less_than_is_known_has_to_be_meant(self):
        self.print_(5)
        self.assertEqual(self.type("3"), {"saved": False, "known": 5})
        self.assertEqual(self.hours(), {FIRST_ID: 5})
        self.assertEqual(self.type("3", sure=True), {"saved": True})
        self.assertEqual(self.hours(), {FIRST_ID: 3})
        self.assertEqual(self.type("5"), {"saved": True})

    def test_a_request_without_hours_never_clears(self):
        self.type("968")
        with self.assertRaises(ValueError):
            web.set_hours(self.all.shop, {"printer": FIRST_ID})
        self.assertEqual(self.hours(), {FIRST_ID: 968})

    def test_each_printer_has_its_own(self):
        attic = self.add(**self.ATTIC)["printer"]
        self.type("968")
        self.type("12", attic)
        self.assertEqual(self.hours(), {FIRST_ID: 968, attic: 12})
        with self.assertRaisesRegex(ValueError, "Pick a printer"):
            self.type("5", None)

    def test_entered_before_connecting(self):
        attic = self.add()["printer"]
        self.type("12", attic)
        self.setup.set_printer({"printer": attic, "model": "P1S"} | self.ATTIC)
        self.assertEqual(self.hours()[attic], 12)
        self.setup.set_printer({"printer": attic, "model": "P1S"} | self.ATTIC | {"serial": "01P00A000000009"})
        self.assertEqual(self.hours()[attic], 0)  # another one, which didn't print those
        self.setup.set_printer({"printer": attic, "model": "P1S"} | self.ATTIC)
        self.assertEqual(self.hours()[attic], 12)

    def test_a_printer_that_was_saved_as_another_model(self):
        self.setup.printers.change(FIRST_ID, lambda saved: saved | {"serial": "32X00A000000000"})
        self.type("968")
        self.setup.set_printer({"printer": FIRST_ID, "model": "H3C"})
        self.assertEqual((self.setup.model(), self.hours()), ("H3C", {FIRST_ID: 968}))

    def test_deleted_and_added_again(self):
        attic = self.add(**self.ATTIC)["printer"]
        self.type("12", attic)
        self.setup.remove_printer({"printer": attic})
        self.assertEqual(self.add()["printer"], attic)
        self.assertEqual(self.hours()[attic], 12)
        self.setup.set_printer({"printer": attic, "model": "P1S"} | self.ATTIC)
        self.assertEqual(self.hours()[attic], 12)

    def test_what_guests_get(self):
        self.type("968")
        owner, guest = self.all.shop.state(), self.all.shop.guest_state()
        care = guest["printers"][0]["care"]
        self.assertEqual((care["hours"], list(care["reading"])), (968, ["at"]))
        self.assertNotIn("known", care)
        self.assertIn("known", owner["printers"][0]["care"])
        self.assertNotIn(ONE["serial"], json.dumps([owner, guest]))


class RemovingTest(Adding):
    """Three printers: a P2S, a P2S 2 and a P1S called Attic."""

    P2S_2 = {"ip": "192.168.1.21", "serial": "22E8AJ000000001", "code": "9"}

    def setUp(self):
        super().setUp()
        support.write_data(self.folder, printer=support.SEVERAL)
        self.all.printers.refresh()
        for printer_id, model in ((FIRST_ID, "P2S"), ("b2", "P2S"), ("c3", "P1S")):
            self.all.accessories.swap_printer(model, "", printer_id)
            self.all.care.use(model, printer_id)

    def remove(self, printer_id):
        self.setup.remove_printer({"printer": printer_id})

    def used_by(self, printer_id):
        return sorted(p["name"] for p in self.all.accessories.parts if used(p, printer_id))

    def owned(self):
        return sorted((p["name"], p["qty"]) for p in self.all.accessories.parts)

    def file(self):
        return json.loads((self.folder / "printer.json").read_text())

    def test_names(self):
        for name, problem in (("  ", "Give"), ("x" * 31, "up to 30"), ("p2s 2", "already have"), ("attic", "already have")):
            with self.subTest(name), self.assertRaisesRegex(ValueError, problem):
                self.setup.rename_printer({"printer": FIRST_ID, "name": name})
        with self.assertRaisesRegex(ValueError, "no longer"):
            self.setup.rename_printer({"printer": "gone", "name": "x"})
        self.setup.rename_printer({"printer": "c3", "name": " Shed \n one "})
        self.setup.rename_printer({"printer": "b2", "name": "p2s 2"})  # its own, written otherwise
        self.assertEqual(self.names(), ["P2S", "p2s 2", "Shed one"])
        self.assertEqual(self.setup.saved("c3")["code"], "33333333")

    def test_removing_loses_nothing_but_the_connection(self):
        self.all.library.spools.append(support_spool("x"))
        self.all.library.assign_slot("0-1", "x", None, "b2")
        self.all.projects.prints.track({"subtask_name": "ears", "gcode_state": "RUNNING", "printer": "b2", "model": "P2S"}, {})
        self.all.care.mark({"task": "xy"}, "P2S", "b2")
        owned, follower = self.owned(), self.all.printers.of("b2")
        first = self.used_by(FIRST_ID)
        self.assertTrue(self.used_by("b2"))
        self.remove("b2")
        self.assertEqual(self.names(), ["P2S", "Attic"])
        self.assertTrue(follower.stopped.is_set())
        self.assertEqual((self.owned(), self.used_by("b2"), self.used_by(FIRST_ID)), (owned, [], first))
        self.assertEqual(self.all.library.data["slots"], {"b2/0-1": "x"})
        self.assertIn("xy", self.all.care.data["printers"]["b2"]["done"])
        (print_,) = self.all.projects.prints.prints
        self.assertEqual((print_["result"], bool(print_["ended"])), ("unknown", True))
        text = (self.folder / "printer.json").read_text()
        for secret in ("22222222", "pin-2", "192.168.1.21"):
            self.assertNotIn(secret, text)
        self.assertEqual((self.folder / "printer.json").stat().st_mode & 0o777, 0o600)
        self.assertNotIn("22E8AJ000000001", json.dumps([self.all.shop.state(), self.all.shop.guest_state(), self.setup.view()]))
        with self.assertRaisesRegex(ValueError, "no longer"):
            self.remove("b2")

    def test_it_comes_back_as_it_was(self):
        had, owned = self.used_by("b2"), self.owned()
        self.remove("b2")
        reply = self.add(model="P2S")  # as the page does it: the model, then the connection
        self.assertEqual(reply["printer"], "b2")
        reply = self.setup.set_printer({"printer": "b2", "model": "P2S"} | self.P2S_2)
        self.assertEqual((reply["printer"], reply["connected"]), ("b2", True))
        self.assertEqual((self.used_by("b2"), self.owned(), self.names()), (had, owned, ["P2S", "Attic", "P2S 2"]))
        self.assertFalse({"known", "removed"} & (self.file().keys() | self.setup.saved("b2").keys()))
        self.assertNotIn("was_with", json.dumps(self.all.accessories.parts))

    def test_one_of_the_same_model_that_is_another(self):
        self.remove("b2")
        self.assertEqual(self.add(model="P2S")["printer"], "b2")
        other = {"printer": "b2", "model": "P2S", "ip": "192.168.1.40", "serial": "22E8AJ000000009", "code": "1"}
        self.setup.attempt = mock.Mock(side_effect=TimeoutError)
        self.assertEqual(self.setup.set_printer(other)["printer"], "b2")  # it may be a slip, so nothing changes yet
        self.setup.attempt = lambda *_: ("new-pin", None)
        printer_id = self.setup.set_printer(other)["printer"]
        self.assertNotIn(printer_id, (FIRST_ID, "b2", "c3"))
        self.assertEqual(self.names(), ["P2S", "Attic", "P2S 2"])
        self.assertEqual([p["id"] for p in self.file()["removed"]], ["b2"])
        self.assertNotIn("done", str(self.all.care.data["printers"][printer_id]["done"]))
        self.assertEqual(self.add(model="P2S", **self.P2S_2)["printer"], "b2")

    def test_the_first_can_go_too(self):
        second = self.setup.saved("b2")
        self.remove(FIRST_ID)
        self.assertEqual((self.names(), self.setup.saved("b2")), (["P2S 2", "Attic"], second))
        self.assertEqual(self.setup.which({"printer": "b2"}), "b2")
        self.assertNotIn(self.add(model="A1 mini", ams="AMS lite")["printer"], (FIRST_ID, "b2", "c3"))
        self.assertEqual(self.add(model="P2S")["printer"], FIRST_ID)
        self.assertEqual(self.names()[0], "P2S")

    def test_all_of_them_can_go(self):
        for printer_id in (FIRST_ID, "b2", "c3"):
            self.remove(printer_id)
        self.assertEqual((self.names(), self.all.shop.state()["printers"]), ([], []))
        self.assertNotEqual(self.add(model="A1 mini", ams="AMS lite")["printer"], FIRST_ID)  # not the P2S's things
        with self.assertRaisesRegex(ValueError, "no longer"):
            self.remove(FIRST_ID)

    def test_its_prints_are_no_other_printers_hours(self):
        base = {"start": 1000, "end": 4600, "ok": True, "grams": 0, "mm": 0, "name": "", "split": []}
        self.all.care.history = {"1": base | {"serial": "22E8AJ000000001"}, "2": base | {"serial": "22E8AJ000000000"}}
        hour = {"name": "x", "model": "P2S", "started": 90000, "ended": 93600, "result": "finished", "used": {}}
        self.all.projects.prints.prints[:] = [hour | {"id": "p", "job": "9", "printer": "b2"}]
        for gone in ("b2", "c3"):
            self.remove(gone)
            self.assertEqual(self.all.shop.state()["printers"][0]["care"]["prints"], 1)

    def test_what_another_uses_by_now_stays_there(self):
        parts = self.all.accessories.parts
        plate = next(p for p in parts if p["kind"] == "plate" and used(p, "b2"))
        plate["qty"] = 1
        plate.pop("in_use", None)
        save_uses(plate, {"b2": 1})
        self.remove("b2")
        put_on(plate, FIRST_ID)
        self.add(model="P2S")
        self.assertEqual((used(plate, FIRST_ID), used(plate, "b2")), (1, 0))

    def test_a_follower_that_was_still_busy_brings_nothing_back(self):
        self.remove("b2")
        self.setup.printers.change("b2", lambda saved: saved)
        self.assertEqual(self.names(), ["P2S", "Attic"])
