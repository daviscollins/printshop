import support
from printshop.settings import Settings


class SettingsTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.settings = Settings(self.folder)

    def test_cost_is_off_until_its_turned_on(self):
        self.assertEqual(self.settings.view(), {"cost": False, "kg_price": None})
        self.settings.edit({"cost": True})
        self.settings.edit({"kg_price": "19.99"})
        self.assertEqual(Settings(self.folder).view(), {"cost": True, "kg_price": 19.99})
        self.settings.edit({"kg_price": ""})
        self.assertEqual(self.settings.view(), {"cost": True, "kg_price": None})

    def test_what_setup_writes_and_what_it_cant_read(self):
        (self.folder / "settings.json").write_text('{"cost": true}\n')
        self.assertTrue(self.settings.view()["cost"])
        for broken in ("{", "[]"):
            (self.folder / "settings.json").write_text(broken)
            self.assertFalse(self.settings.view()["cost"])

    def test_a_price_has_to_make_sense(self):
        for price in ("cheap", -1):
            with self.assertRaises(ValueError):
                self.settings.edit({"kg_price": price})
