import re
import unittest

import support
from printshop import models
from printshop.accessories import printer_model


class ModelTest(unittest.TestCase):
    def test_a_serial_number_says_which_model(self):
        for serial, found in {"22E8XXXXXXXX": "P2S", " 01p00A000000": "P1S", "00M00A000000": None, "03900A000000": "A1", "03000A000000": "A1 mini", "20P000000000": "X2D", "32X00A000000": "H3C", "33100A000000": "P3C", "ZZZ": "", "": ""}.items():
            self.assertEqual(models.model_of_serial(serial), found, serial)

    def test_only_what_is_ready_is_offered(self):
        self.assertEqual([name for name in models.MODELS if models.is_offered(name)], ["P2S", "P1S", "A1", "A1 mini", "X2D", "H3C", "P3C"])
        self.assertFalse(models.is_offered("X1C"))

    def test_the_page_offers_each_model_the_same_ams_units(self):
        page = (support.ROOT / "web/src/lib/models.ts").read_text()
        listed = re.findall(r'id: "([\w ]+)",.*?ams: \[([^\]]+)\]', page, re.S)
        found = [(name, tuple(re.findall(r'"([^"]+)"', units))) for name, units in listed]
        self.assertEqual(found, [(name, m.ams) for name, m in models.MODELS.items()])

    def test_only_an_a1_takes_an_ams_lite(self):
        self.assertEqual([name for name, m in models.MODELS.items() if "AMS lite" in m.ams], ["A1", "A1 mini"])

    def test_an_x2d_has_two_nozzles_and_shares_the_p2s_hotends_and_plates(self):
        x2d = models.MODELS["X2D"]
        self.assertEqual(x2d.nozzles, ("auxiliary", "main"))  # by the id the printer reports them under
        self.assertEqual((x2d.hotends, x2d.bed, x2d.ams), ("P2S", 256, models.BOXED_AMS))

    def test_an_a1_mini_is_not_an_a1(self):
        names = ["Bambu Lab A1", "Bambu Lab A1 mini", "Bambu Lab A1mini", "Bambu Lab P1S"]
        self.assertEqual([printer_model(name) for name in names], ["A1", "A1 mini", "A1 mini", "P1S"])

    def test_the_page_has_the_same_hotend_groups_and_bed_sizes(self):
        page = (support.ROOT / "web/src/lib/models.ts").read_text()
        found = re.findall(r'id: "([\w ]+)",.*?hotendGroup: "([\w ]+)",\s+bed: (\d+),', page, re.S)
        self.assertEqual(found, [(name, m.hotends, str(m.bed)) for name, m in models.MODELS.items()])

    def test_the_page_names_the_same_nozzles(self):
        page = (support.ROOT / "web/src/lib/models.ts").read_text()
        listed = re.findall(r'id: "([\w ]+)",.*?nozzles: \[([^\]]*)\]', page, re.S)
        found = [(name, tuple(re.findall(r'"([^"]+)"', names))) for name, names in listed]
        self.assertEqual(found, [(name, m.nozzles) for name, m in models.MODELS.items()])

    def test_the_page_knows_the_same_racks_and_built_in_ams_units(self):
        page = (support.ROOT / "web/src/lib/models.ts").read_text()
        found = re.findall(r'id: "([\w ]+)",.*?tools: (\d+),\s+ownAms: "([^"]*)",', page, re.S)
        self.assertEqual(found, [(name, str(m.tools), m.own_ams) for name, m in models.MODELS.items()])

    def test_the_first_five_have_no_rack_and_no_ams_of_their_own(self):
        five = [models.MODELS[name] for name in ("P2S", "P1S", "A1", "A1 mini", "X2D")]
        self.assertEqual([(m.tools, m.own_ams) for m in five], [(0, "")] * 5)

    def test_an_h3c_and_a_p3c_have_a_rack_and_an_ams_of_their_own(self):
        both = [models.MODELS[name] for name in ("H3C", "P3C")]
        self.assertEqual([(m.tools, m.own_ams, m.bed) for m in both], [(9, "AMS 3H", 330), (7, "AMS 3P", 256)])
        self.assertEqual([m.nozzles for m in both], [(), ()])  # the tools say it
        for model in both:  # its own is neither picked in setup nor an accessory
            self.assertEqual(model.ams, models.BOXED_AMS)

    def test_the_page_knows_what_is_in_each_box(self):
        page = (support.ROOT / "web/src/lib/models.ts").read_text()
        page = page.replace("spares: RACK_SPARES", "spares: " + re.search(r"RACK_SPARES = (\[.*?\]);", page, re.S)[1])
        listed = re.findall(r'id: "([\w ]+)",\s+name:.*?spares: \[(.*?)\]', page, re.S)
        found = [(name, sorted(re.findall(r'"([^"]+)"', names))) for name, names in listed]
        self.assertEqual(found, [(name, sorted(m.spares)) for name, m in models.MODELS.items()])

    def test_the_first_four_have_one_nozzle(self):
        self.assertEqual([models.MODELS[name].nozzles for name in ("P2S", "P1S", "A1", "A1 mini")], [()] * 4)

    def test_the_page_describes_the_same_models(self):
        page = (support.ROOT / "web/src/lib/models.ts").read_text()
        described = re.findall(r'id: "([\w ]+)",\s+name: "[^"]+",.*?offered: (true|false)', page, re.S)
        self.assertEqual(described, [(name, str(m.offered).lower()) for name, m in models.MODELS.items()])
