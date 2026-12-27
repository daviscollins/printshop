import re
import unittest

import support
from printshop import models


class ModelTest(unittest.TestCase):
    def test_a_serial_number_says_which_model(self):
        for serial, found in {"22E8XXXXXXXX": "P2S", " 01p00A000000": "P1S", "00M00A000000": None, "ZZZ": "", "": ""}.items():
            self.assertEqual(models.model_of_serial(serial), found, serial)

    def test_only_what_is_ready_is_offered(self):
        self.assertEqual([name for name in models.MODELS if models.is_offered(name)], ["P2S", "P1S"])
        self.assertFalse(models.is_offered("X1C"))

    def test_the_page_offers_the_same_ams_units(self):
        page = (support.ROOT / "web/src/lib/models.ts").read_text()
        listed = re.search(r"AMS_UNITS = \[([^\]]+)\]", page)[1]
        self.assertEqual(tuple(re.findall(r'"([^"]+)"', listed)), models.AMS_UNITS)

    def test_the_page_describes_the_same_models(self):
        page = (support.ROOT / "web/src/lib/models.ts").read_text()
        described = re.findall(r'id: "(\w+)",\s+name: "[^"]+",\s+offered: (true|false)', page)
        self.assertEqual(described, [(name, str(m.offered).lower()) for name, m in models.MODELS.items()])
