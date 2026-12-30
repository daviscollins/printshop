import support
from printshop.settings import Settings

DAILY = {"check_updates": True}


class SettingsTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.settings = Settings(self.folder)

    def test_cost_is_off_until_its_turned_on(self):
        self.assertEqual(self.settings.view(), {"cost": False, "kg_price": None, "edge_g": 30, "hide_usage": False} | DAILY)
        self.settings.edit({"cost": True})
        self.settings.edit({"kg_price": "19.99"})
        saved = {"cost": True, "kg_price": 19.99, "edge_g": 30, "hide_usage": False} | DAILY
        self.assertEqual(Settings(self.folder).view(), saved)
        self.settings.edit({"kg_price": ""})
        self.assertEqual(self.settings.view(), {"cost": True, "kg_price": None, "edge_g": 30, "hide_usage": False} | DAILY)

    def test_what_setup_writes_and_what_it_cant_read(self):
        (self.folder / "settings.json").write_text('{"cost": true}\n')
        self.assertTrue(self.settings.view()["cost"])
        for broken in ("{", "[]"):
            (self.folder / "settings.json").write_text(broken)
            self.assertFalse(self.settings.view()["cost"])

    def test_damaged_settings_are_set_aside_by_the_next_change(self):
        file = self.folder / "settings.json"
        for broken in ('{"cost": true', "[]"):
            file.write_text(broken)
            self.settings.view()
            self.assertEqual(file.read_text(), broken)  # looking changes nothing
            self.settings.edit({"edge_g": 50})
            self.settings.edit({"edge_g": 60})
            self.assertEqual(self.settings.view()["edge_g"], 60)
            (aside,) = self.folder.glob("settings.unreadable-*.json")
            self.assertEqual(aside.read_text(), broken)
            aside.unlink()

    def test_a_price_has_to_make_sense(self):
        for price in ("cheap", -1):
            with self.assertRaises(ValueError):
                self.settings.edit({"kg_price": price})

    def test_the_edge_can_be_set_and_turned_off(self):
        self.settings.edit({"edge_g": "45"})
        self.assertEqual(Settings(self.folder).view()["edge_g"], 45)
        self.settings.edit({"edge_g": 0})
        self.assertEqual(self.settings.view()["edge_g"], 0)
        for edge in ("", "lots", -1):
            with self.assertRaises(ValueError):
                self.settings.edit({"edge_g": edge})

    def test_the_daily_check_is_on_until_its_turned_off(self):
        self.settings.edit({"check_updates": False})
        self.settings.edit({"cost": True})
        self.assertFalse(Settings(self.folder).view()["check_updates"])
        self.settings.edit({"check_updates": True})
        self.assertTrue(self.settings.view()["check_updates"])
