import json
import unittest
from unittest import mock

import support
from printshop import maintenance, models, mqtt, printer


class PacketTest(unittest.TestCase):
    def test_a_packet_is_taken_once_it_is_whole(self):
        for size in (5, 127, 128, 70_000):
            body = bytes(size)
            packet = bytes([mqtt.PUBLISH]) + mqtt.packet_length(size) + body
            self.assertIsNone(mqtt.take_packet(packet[:-1]))
            self.assertEqual(mqtt.take_packet(packet + b"next"), (mqtt.PUBLISH, body, b"next"))

    def test_nonsense_is_an_error(self):
        with self.assertRaises(ConnectionError):
            mqtt.take_packet(b"\x30\xff\xff\xff\xff\xff")


class FeedingTest(unittest.TestCase):
    def feeding(self, *reports, model="P2S"):
        state = {}
        for report in reports:
            printer.merge_report(state, report, partial=True)
        return printer.feeding(state, model)

    def test_the_slot_the_printer_says_is_in_use(self):
        start = {"gcode_state": "RUNNING", "ams": {"tray_now": "6"}}
        self.assertEqual(self.feeding(start), {"1-2"})
        self.assertEqual(self.feeding(start, {"ams": {"ams": []}}), {"1-2"})  # a later report says nothing of it
        self.assertEqual(self.feeding(start, {"ams": {"tray_now": "128"}}), {"128-0"})

    def test_nothing_is_feeding_without_a_print_or_from_the_ams(self):
        self.assertEqual(self.feeding({"gcode_state": "FINISH", "ams": {"tray_now": "0"}}), set())
        for now in ("254", "255", "odd", None):
            with self.subTest(now):
                self.assertEqual(self.feeding({"gcode_state": "RUNNING", "ams": {"tray_now": now}}), set())

    def test_two_nozzles_are_read_from_the_extruders(self):
        extruders = {"extruder": {"info": [{"id": 0, "snow": 0x0102}, {"id": 1, "snow": 0xFFFF}]}}
        report = {"gcode_state": "RUNNING", "device": extruders, "ams": {"tray_now": "0"}}
        self.assertEqual(self.feeding(report, model="X2D"), {"1-2"})
        self.assertEqual(self.feeding({"gcode_state": "RUNNING", "ams": {"tray_now": "0"}}, model="X2D"), set())


class ReportTest(unittest.TestCase):
    def setUp(self):
        self.state = {}
        self.report(tray_exist_bits="3", ams=[{"id": "0", "temp": "24", "tray": [self.tray(0), self.tray(1)]}])

    def tray(self, number, **fields):
        return {"id": str(number), "tray_type": "PLA", "tray_color": "FF0000FF", "remain": 80} | fields

    def report(self, **ams):
        printer.merge_report(self.state, json.loads(json.dumps({"ams": ams})))

    @property
    def trays(self):
        return self.state["ams"]["ams"]["0"]["tray"]

    def test_later_reports_only_hold_what_changed(self):
        self.report(ams=[{"id": "0", "tray": [{"id": "1", "remain": 79}]}])
        self.assertEqual(self.trays["1"], self.tray(1, remain=79))
        self.assertEqual(self.state["ams"]["ams"]["0"]["temp"], "24")

    def test_an_emptied_tray(self):
        self.report(ams=[{"id": "0", "tray": [{"id": "1", "state": 9}]}])
        self.assertEqual(printer.parse_tray(self.trays["1"], False), {"loaded": False, "present": False})
        self.assertEqual(printer.parse_tray(self.trays["1"], True), {"loaded": False, "present": True})

    def test_unexpected_data_is_left_out(self):
        printer.merge_report(self.state, {"ams": "odd"})
        self.assertEqual(self.trays["0"], self.tray(0))

    def test_which_ams_it_is(self):
        units = [("0", "1003"), ("1", "2001"), ("128", "4"), ("129", None), ("2", None), ("3", "odd")]
        found = [printer.model_of(unit, {"info": info} if info else {}) for unit, info in units]
        self.assertEqual(found, ["AMS 2 Pro", "AMS", "AMS HT", "AMS HT", "", ""])

    def test_an_ams_is_called_what_it_is(self):
        self.assertEqual(printer.unit_names(["AMS 2 Pro", "AMS HT"]), ["AMS 2 Pro", "AMS HT"])
        self.assertEqual(printer.unit_names(["AMS lite"]), ["AMS lite"])
        self.assertEqual(printer.unit_names([""]), ["AMS"])

    def test_two_of_a_kind_are_numbered(self):
        names = printer.unit_names(["AMS 2 Pro", "AMS", "AMS 2 Pro", "AMS HT", "AMS HT"])
        self.assertEqual(names, ["AMS 2 Pro #1", "AMS", "AMS 2 Pro #2", "AMS HT #1", "AMS HT #2"])

    def test_the_page_gets_each_units_name(self):
        units = [("0", {"info": "1003", "tray": {}}), ("128", {"info": "4", "tray": {}})]
        self.assertEqual([u["name"] for u in printer.view_units(units, {})], ["AMS 2 Pro", "AMS HT"])

    def test_occupied_slots(self):
        bits = 0b1_0000_0000_0010_0001
        slots = [("0", "0"), ("0", "1"), ("1", "1"), ("128", "0"), ("129", "0"), ("9", "0")]
        found = [printer.is_occupied(bits, *slot) for slot in slots]
        self.assertEqual(found, [True, False, True, True, False, None])

    def test_weight_is_only_known_with_a_tag(self):
        tagged = printer.parse_tray(self.tray(0, tray_uuid="AB12", tray_weight="1000"))
        self.assertEqual((tagged["rfid"], tagged["left"]), ("AB12", 800))
        untagged = printer.parse_tray(self.tray(0, tray_uuid="0" * 32, tray_weight="1000"))
        self.assertEqual((untagged["rfid"], untagged["left"]), ("", None))


class OneNozzleTest(unittest.TestCase):
    def test_one_nozzle_is_a_list_of_one_with_no_name(self):
        state = {"nozzle_diameter": "0.4", "nozzle_type": "hardened_steel", "nozzle_temper": 220}
        self.assertEqual(printer.view_nozzles(state, "P2S"), [{"which": "", "size": "0.4", "made": "hardened steel"}])
        self.assertEqual(printer.view_nozzles({}, "P2S"), [])
        self.assertEqual(maintenance.live_readings(state, "P2S"), {"nozzle": 220})


class X2DReportTest(unittest.TestCase):
    """Made-up reports in the shape of an X2D's: an AMS 2 Pro and an AMS HT, and a `device` block."""

    def setUp(self):
        self.state = {}
        tray = {"tray_type": "PLA", "tray_color": "FF0000FF", "remain": 80, "tray_uuid": "A" * 32, "tray_weight": "1000"}
        self.report(
            gcode_state="RUNNING",
            mc_percent=40,
            subtask_name="bracket",
            ams={
                "tray_exist_bits": "1000f",
                "ams": [
                    {"id": "0", "info": "11001103", "tray": [tray | {"id": "0"}]},
                    {"id": "128", "info": "10002004", "tray": [tray | {"id": "0", "tray_type": "PVA"}]},
                ],
            },
            device={"nozzle": {"exist": 3, "info": []}, "extruder": {"info": []}},
        )

    def report(self, **fields):
        printer.merge_report(self.state, json.loads(json.dumps(fields)))

    def test_slots_and_progress_are_read(self):
        kinds = [printer.model_of(unit_id, unit) for unit_id, unit in self.state["ams"]["ams"].items()]
        self.assertEqual(kinds, ["AMS 2 Pro", "AMS HT"])
        tray = printer.parse_tray(self.state["ams"]["ams"]["128"]["tray"]["0"], True)
        self.assertEqual((tray["loaded"], tray["type"], tray["left"]), (True, "PVA", 800))
        self.assertEqual(printer.view_job(self.state)["pct"], 40)

    def test_a_report_of_one_part_of_the_device_keeps_the_others(self):
        self.report(device={"extruder": {"info": [{"id": 0}]}})
        self.assertEqual(self.state["device"]["nozzle"]["exist"], 3)
        self.assertEqual(self.state["device"]["extruder"]["info"], [{"id": 0}])


class TwoNozzleTest(unittest.TestCase):
    """An X2D reports its main nozzle as 1 and its auxiliary as 0."""

    def state(self, exist=3, **fields):
        return {
            "nozzle_diameter": "0.8",
            "nozzle_type": "stainless_steel",
            "nozzle_temper": 99,
            "device": {
                "nozzle": {"exist": exist, "info": [{"id": 0, "diameter": "0.2", "type": "HS00"}, {"id": 1, "diameter": 0.4, "type": "HH05"}]},
                # the current temperature is the low half, the target the high half
                "extruder": {"info": [{"id": 0, "temp": 210 << 16 | 180}, {"id": 1, "temp": 220 << 16 | 220}]},
            },
        } | fields

    def test_each_nozzle_is_named_with_the_main_one_first(self):
        self.assertEqual(
            printer.view_nozzles(self.state(), "X2D"),
            [{"which": "main", "size": "0.4", "made": "tungsten carbide"}, {"which": "auxiliary", "size": "0.2", "made": "stainless steel"}],
        )
        self.assertEqual(maintenance.live_readings(self.state(), "X2D"), {"main": 220, "auxiliary": 180})

    def test_what_is_not_fitted_or_not_said_is_left_out(self):
        self.assertEqual([n["which"] for n in printer.view_nozzles(self.state(exist=2), "X2D")], ["main"])
        single = {"nozzle_diameter": "0.4", "nozzle_temper": 220}
        self.assertEqual(printer.view_nozzles(single, "X2D"), [])
        self.assertEqual(maintenance.live_readings(single, "X2D"), {})
        odd = {"device": {"nozzle": {"info": "odd"}, "extruder": {"info": [None, {"id": 7}, {"id": 1, "temp": "x"}]}}}
        self.assertEqual(printer.view_nozzles(odd, "X2D"), [])
        self.assertEqual(maintenance.live_readings(odd, "X2D"), {})

    def test_which_nozzle_an_ams_feeds(self):
        def feeds(info, aux="0", model="X2D"):
            return printer.feeds({"info": info} if info else {}, aux, model)

        self.assertEqual([feeds("11001103"), feeds("11001003")], ["main", "auxiliary"])
        switched = f"{1 << 29:X}"  # a Filament Track Switch is fitted
        self.assertEqual(feeds("11001E03", switched), "both")
        self.assertEqual([feeds("11001E03"), feeds(None), feeds("odd"), feeds("11001103", model="P2S")], ["", "", "", ""])


class PartialReportTest(unittest.TestCase):
    """A P1S, which after its first status only says what changed. The reports are made up: there's none to record."""

    def setUp(self):
        self.state = {}
        self.report(tray_exist_bits="3", ams=[{"id": "0", "tray": [self.tray(0), self.tray(1)]}])

    def tray(self, number):
        return {"id": str(number), "tray_type": "PLA", "tray_color": "FF0000FF", "remain": 80}

    def report(self, **ams):
        printer.merge_report(self.state, json.loads(json.dumps({"ams": ams})), partial=True)

    def loaded(self, number):
        ams = self.state["ams"]
        tray = ams["ams"]["0"]["tray"][str(number)]
        return printer.parse_tray(tray, printer.is_occupied(printer.slot_bits(ams), "0", str(number)))["loaded"]

    def test_a_word_about_a_loaded_slot_leaves_it_loaded(self):
        self.report(ams=[{"id": "0", "tray": [{"id": "1", "state": 11}]}])
        self.assertTrue(self.loaded(1))

    def test_a_slot_the_ams_no_longer_feels_is_emptied(self):
        self.report(tray_exist_bits="1")
        self.assertFalse(self.loaded(1))
        self.report(tray_exist_bits="3", ams=[{"id": "0", "tray": [{"id": "1", "state": 11}]}])
        self.assertFalse(self.loaded(1))  # another spool, and nothing known about it yet

    def test_no_chamber_reading(self):
        state = {"nozzle_temper": 220, "chamber_temper": 5}
        self.assertEqual(maintenance.live_readings(state, "P1S"), {"nozzle": 220})
        self.assertIn("chamber", maintenance.live_readings(state, "P2S"))

    def test_an_ams_that_does_not_say_which_it_is(self):
        self.assertEqual(printer.model_of("0", {}), "")


class A1LiteTest(unittest.TestCase):
    """An A1 with an AMS lite. The reports are made up: there's none to record."""

    def setUp(self):
        self.state = {}
        self.report(tray_exist_bits="3", ams=[{"id": "0", "temp": "0.0", "tray": [self.tray(0), self.tray(1)]}])

    def tray(self, number):
        return {"id": str(number), "tray_type": "PLA", "tray_color": "FF0000FF", "remain": 80}

    def report(self, **ams):
        printer.merge_report(self.state, json.loads(json.dumps({"ams": ams})), partial=models.MODELS["A1"].partial)

    def units(self, info=None, picked="AMS lite"):
        units = list(self.state["ams"]["ams"].items())
        if info:
            units = [(unit_id, unit | {"info": info}) for unit_id, unit in units]
        ams = self.state["ams"]
        bits = printer.slot_bits(ams)
        trays = {
            f"{u}-{t}": printer.parse_tray(tray, printer.is_occupied(bits, u, t))
            for u, unit in units
            for t, tray in unit["tray"].items()
        }
        return printer.view_units(units, trays, "A1", picked)

    def test_only_changes_keep_slots_loaded_until_one_empties(self):
        self.report(ams=[{"id": "0", "tray": [{"id": "1", "state": 11}]}])
        self.assertEqual([slot["loaded"] for slot in self.units()[0]["slots"]], [True, True])
        self.report(tray_exist_bits="1")
        self.assertEqual([slot["loaded"] for slot in self.units()[0]["slots"]], [True, False])

    def test_a_lite_has_no_readings(self):
        for info in ("1002", "5", None):
            unit = self.units(info)[0]
            found = (unit["model"], unit["name"], unit["humidity"], unit["temp"], unit["drying"])
            self.assertEqual(found, ("AMS lite", "AMS lite", None, None, 0), info)

    def test_only_a_lite_that_was_picked_is_assumed(self):
        self.assertEqual(self.units(picked="AMS 2 Pro")[0]["model"], "")
        self.assertEqual(printer.unit_model("0", {}, "P2S", "AMS lite"), "")
        self.assertEqual(printer.unit_model("0", {"info": "1003"}, "A1", "AMS lite"), "AMS 2 Pro")

    def test_no_chamber_reading(self):
        state = {"nozzle_temper": 220, "chamber_temper": 5}
        self.assertEqual(maintenance.live_readings(state, "A1"), {"nozzle": 220})

    def test_a_boxed_ams_on_an_a1_has_its_readings(self):
        units = [("0", {"info": "1003", "humidity_raw": "18", "temp": "24", "tray": {}})]
        unit = printer.view_units(units, {}, "A1", "AMS 2 Pro")[0]
        self.assertEqual((unit["model"], unit["humidity"], unit["temp"]), ("AMS 2 Pro", 18, 24))


class StatusRequestTest(support.TestInFolder):
    """How often a full status is asked for, and that nothing else is ever sent."""

    def connect(self, model, serial, times, clock):
        asked = []

        class Connection:
            fingerprint = "f"
            socket = mock.Mock()

            def __init__(self, *_):
                self.reads = 0

            def request_status(self):
                asked.append(clock[0])

            def next_report(self):
                self.reads += 1
                if self.reads > 1:
                    raise ConnectionError("gone")

            def ping(self):
                pass

            def close(self):
                pass

        settings = {"model": model, "ip": "192.168.1.20", "serial": serial, "code": "1", "pin": "f"}
        follower = printer.Printer(self.folder, None, None, None, None, None)
        with mock.patch.object(printer, "PrinterConnection", Connection), mock.patch.object(printer.time, "time", lambda: clock[0]):
            for at in times:
                clock[0] = at
                follower.follow(settings)
        return asked

    def test_a_p1s_is_asked_at_most_once_in_five_minutes(self):
        self.assertEqual(self.connect("P1S", "01P00A000000000", [1000, 1015, 1200, 1301], [0]), [1000, 1301])

    def test_a_p2s_is_asked_every_time_it_connects(self):
        self.assertEqual(self.connect("P2S", "22E8AJ000000000", [1000, 1015], [0]), [1000, 1015])

    def test_a_p1s_that_setup_just_asked_is_not_asked_again(self):
        follower = printer.Printer(self.folder, None, None, None, None, None)
        with mock.patch.object(printer.time, "time", lambda: 1000):
            follower.seed("P1S", "01P00A000000000", {"gcode_state": "IDLE", "nozzle_temper": 20})
        self.assertEqual((follower.state["gcode_state"], follower.state_of, follower.asked_at), ("IDLE", "01P00A000000000", 1000))

    def test_the_status_request_is_all_that_is_ever_published(self):
        for model in models.MODELS:
            with self.subTest(model):
                sent = []
                connection = object.__new__(mqtt.PrinterConnection)
                connection.serial, connection.socket = "22E", mock.Mock(sendall=sent.append)
                connection.request_status()
                connection.ping()
                published = [p for p in sent if p[0] == mqtt.PUBLISH]
                self.assertEqual(len(published), 1)
                self.assertIn(b'"command": "pushall"', published[0])
        source = (support.ROOT / "app/printshop/mqtt.py").read_text()
        self.assertEqual(source.count("self.send(PUBLISH"), 1)



if __name__ == "__main__":
    unittest.main()
