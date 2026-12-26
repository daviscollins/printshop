import json
import unittest

import support  # noqa: F401  (makes printshop importable)
from printshop import mqtt, printer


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
