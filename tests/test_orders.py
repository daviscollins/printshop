import unittest
from unittest import mock
from unittest.mock import patch

import support  # noqa: F401  (makes printshop importable)
from printshop import order_import, order_parts, orders
from printshop.catalog import CATALOG

BLACK = next(c for c in CATALOG if c["line"] == "PLA Basic" and c["name"] == "Black")
WHITE = next(c for c in CATALOG if c["line"] == "PETG Basic" and "White" in c["name"])

ORDER = f"""
Order US123456789
PLA Basic
{BLACK["name"]} ({BLACK["sku"]}) / Refill / 1 kg
$19.99
x2
PETG Basic
{WHITE["name"]} ({WHITE["sku"]}) / With Spool / 0.5 kg   Qty: 1
$22.99
Bambu Hotend - P2S / H2
0.4 mm Hardened Steel
$39.99 x1
Purple Widget Holder
$5.00
Subtotal $88
You may also like
Glue stick $4
"""


def summary(text):
    return [(i["line"], i["color"], i["qty"], bool(i["check"])) for i in orders.parse(text)["items"]]


class OrdersTest(unittest.TestCase):
    def test_a_whole_order(self):
        order = orders.parse(ORDER)
        self.assertEqual(order["order"], "US123456789")
        self.assertEqual(
            summary(ORDER),
            [
                ("PLA Basic", BLACK["name"], 2, False),
                ("PETG Basic", WHITE["name"], 1, False),
                ("0.4 mm hotend", "Hardened steel", 1, False),
                ("Purple Widget Holder", "", 0, True),  # not a product it knows, so it's only offered
            ],
        )
        self.assertEqual([i["total"] for i in order["items"][:2]], [1000, 500])
        self.assertEqual([i["refill"] for i in order["items"][:2]], [True, False])

    def test_misread_digits(self):
        code = BLACK["sku"].replace("1", "l").replace("0", "O")
        self.assertEqual(summary(f"PLA Basic\nBlack ({code}) / Refill x1"), [("PLA Basic", "Black", 1, False)])

    def test_a_missing_quantity_has_to_be_checked(self):
        self.assertEqual(summary(f"PLA Basic\nBlack ({BLACK['sku']})"), [("PLA Basic", "Black", 1, True)])

    def test_a_quantity_over_the_title(self):
        text = f"3\nPLA Basic\nBlack ({BLACK['sku']}) / Refill\n$10.00\n2\nPETG Basic\nWhite ({WHITE['sku']})"
        self.assertEqual([i["qty"] for i in orders.parse(text)["items"]], [3, 2])

    def test_a_mixed_pack_is_split(self):
        items = orders.parse(f"PLA Basic\nPack ({BLACK['sku']}, {WHITE['sku']}) 1 kg*3 x1")["items"]
        self.assertEqual([i["qty"] for i in items], [2, 1])

    def test_a_set_of_hotends_is_one_of_each_size(self):
        steel, hard = "Stainless steel", "Hardened steel"
        for option, materials in (
            ("0.2mm + 0.4mm", ("", "")),
            ("0.2 / 0.4 mm Combo", ("", "")),
            ("0.2mm Stainless Steel / 0.4mm Hardened Steel", (steel, hard)),
            ("Stainless Steel 0.2mm + Hardened Steel 0.4mm", (steel, hard)),
            ("Hardened Steel 0.2mm & 0.4mm", (hard, hard)),
        ):
            with self.subTest(option):
                self.assertEqual(
                    summary(f"Bambu Hotend - H2/P2S/X2D\n{option}\n$39.98 x2"),
                    [("0.2 mm hotend", materials[0], 2, False), ("0.4 mm hotend", materials[1], 2, False)],
                )

    def test_the_size_picked_counts_over_the_ones_in_the_title(self):
        text = "Bambu Hotend 0.2mm/0.4mm/0.6mm - P2S\n0.6mm Hardened Steel\n$19.99 x1"
        self.assertEqual([i[0] for i in summary(text)][:2], ["0.6 mm hotend"])

    def test_an_email(self):
        email = f"Subject: Order US998877\nFrom: a@example.com\nDate: Tue, 03 Feb 2026 10:00:00 +0000\n\n{ORDER}"
        order = orders.read(email.encode())
        self.assertEqual((order["date"], order["ocr"], len(order["items"])), ("2026-02-03", False, 4))

    def test_two_readings_of_a_picture_are_combined(self):
        readings = [f"PLA Basic\nBlack ({BLACK['sku']}) x1", f"PETG Basic\nWhite ({WHITE['sku']}) x1"]
        with patch.object(orders.order_text, "run", side_effect=readings):
            order = orders.read(support.PNG)
        self.assertEqual({i["sku"] for i in order["items"]}, {BLACK["sku"], WHITE["sku"]})

    def test_other_files_are_turned_away(self):
        with self.assertRaises(orders.order_text.Unreadable):
            orders.read(b"\xff\xfe\x00\x01")


class ForThePickedPrinterTest(unittest.TestCase):
    def note_and_fits(self, title, model):
        item = {"part": "nozzle", "printers": order_parts.listed_printers("nozzle", title), "note": ""}
        order_import.fit_to(item, model)
        return item["note"], item.get("fits")

    def test_the_note_names_the_chosen_printer(self):
        self.assertEqual(self.note_and_fits("Hotend - H2/P2S/X2D", "P2S"), ("", "P2S"))
        note, fits = self.note_and_fits("Hotend - H2/P2S/X2D", "P1S")
        self.assertIn("not the P1S", note)
        self.assertEqual(fits, "P2S")
        self.assertEqual(self.note_and_fits("Hotend - P1 Series", "P1S"), ("", "P1S"))

    def test_nothing_is_said_without_a_printer(self):
        self.assertEqual(self.note_and_fits("Hotend - H2D", ""), ("", None))

    def test_an_imported_spare_records_the_printer_its_line_names(self):
        item = {"part": "care", "line": "Purge wiper", "printers": ["A1"], "note": ""}
        order_import.fit_to(item, "P2S")
        self.assertEqual(item["fits"], "A1")
        glue = {"part": "care", "line": "Glue stick", "printers": ["A1"], "note": ""}
        order_import.fit_to(glue, "P2S")
        self.assertNotIn("fits", glue)

    def test_a_line_for_a_mini_or_the_whole_series(self):
        self.assertEqual(self.note_and_fits("Hotend - A1 mini", "A1 mini"), ("", "A1"))
        self.assertEqual(self.note_and_fits("Hotend - A1 Series", "A1 mini"), ("", "A1"))
        plate = {"part": "plate", "printers": order_parts.listed_printers("plate", "Plate - A1 mini"), "note": ""}
        order_import.fit_to(plate, "P2S")
        self.assertEqual(plate["bed"], "180")

    def test_an_x2d_shares_hotends_and_not_its_wiper(self):
        self.assertEqual(self.note_and_fits("Hotend - H2/P2S/X2D", "X2D"), ("", "P2S"))
        for model, other in (("X2D", False), ("P2S", True)):
            item = {"part": "care", "line": "Purge wiper", "note": ""}
            item["printers"] = order_parts.listed_printers("care", "Purge Wiper - X2D")
            order_import.fit_to(item, model)
            self.assertEqual((bool(item["note"]), item["fits"]), (other, "X2D"), model)
        self.assertEqual(order_parts.find_product("Flow Blocker - X2D"), ("care", "Flow blocker"))
        self.assertEqual(order_parts.find_product("Filament Track Switch"), ("other", "Filament Track Switch"))

    def test_a_line_for_any_of_the_owners_printers_is_accepted(self):
        def fitted(kind, line, *listed):
            item = {"part": kind, "line": line, "printers": list(listed), "note": ""}
            order_import.fit_to(item, "P2S", "A1 mini")
            return item

        self.assertEqual(fitted("nozzle", "Hotend", "P2")["fits"], "P2S")
        mini = fitted("nozzle", "Hotend", "AM")
        self.assertEqual((mini["note"], mini["fits"]), ("", "A1"))
        self.assertEqual(fitted("plate", "Textured PEI plate", "AM")["bed"], "180")
        both = fitted("care", "Silicone sock", "P2", "AM")
        self.assertEqual((both["note"], both["for_models"]), ("", ["P2S", "A1 mini"]))
        self.assertEqual(fitted("care", "Silicone sock")["fits"], "")  # it doesn't say, so it isn't guessed
        self.assertIn("not the P2S or A1 mini", fitted("nozzle", "Hotend", "P1")["note"])

    def read_as(self, title, model):
        """A line from an order, as it's added for the picked printer."""
        (item,) = order_parts.find_parts([title, "Qty: 1", "$29.99"], set())
        order_import.fit_to(item, model)
        importer = order_import.OrderImport(None, mock.Mock(model=lambda: model))
        return item, importer.new_accessory(item, item["line"], item["color"], 1, False, "")

    def test_a_hotend_for_both_racks_and_a_tool_for_one(self):
        for model in ("H3C", "P3C"):
            self.assertEqual(self.note_and_fits("Hotend - H3C/P3C", model), ("", "H3C"))
        self.assertIn("not the P2S", self.note_and_fits("Hotend - H3C/P3C", "P2S")[0])
        for model, other in (("P3C", False), ("H3C", True), ("P2S", True)):
            item, part = self.read_as("0.4mm PrintTool - P3C", model)
            self.assertEqual((bool(item["check"] or item.get("note")), part["fits"]), (other, "P3C"), model)
            self.assertEqual((part["kind"], part["name"], part["size"], part["for_thick"]), ("tool", "PrintTool", "0.4", False))
        _, thick = self.read_as("0.4mm PrintTool (for 2.85mm Filament) - H3C", "H3C")
        self.assertEqual((thick["size"], thick["for_thick"], thick["fits"]), ("0.4", True, "H3C"))
        self.assertNotIn("fits", self.read_as("0.4mm PrintTool", "P2S")[1])

    def test_a_plate_has_to_be_the_size_of_its_bed(self):
        for title, model, bed in (("H3C", "H3C", "330"), ("X2D", "H3C", ""), ("P3C", "P3C", ""), ("H3C", "P3C", "330")):
            item, part = self.read_as(f"Textured PEI Plate - {title}", model)
            self.assertEqual((part.get("bed", ""), bool(item.get("note"))), (bed, title != model), (title, model))
        self.assertIn("not the H3C", self.read_as("Textured PEI Plate - H2 Series", "H3C")[0]["note"])

    def test_what_is_sold_for_the_h3c_and_p3c(self):
        for title, found in {
            "Grease for Toolhead": ("care", "Grease for Toolhead"),
            "Lubricant Grease": ("care", "Lubricant grease"),
            "FEP Tube": ("care", "FEP tube"),
            "Filament Dryer - AMS 3P": ("other", "AMS 3P filament dryer"),
            "Buffer for External AMS - H3C/P3C": ("other", "External AMS buffer"),
            "Ceramic Bypass Feed for AMS 3H/3P": ("other", "Ceramic bypass feed"),
            "BirdsEye Camera - P3C": ("other", "BirdsEye camera"),
            "DrawTool Kit": ("other", "DrawTool"),
            "CutTool with Fine-Point Blade": ("other", "CutTool"),
            "Hotend for 2.85mm Filament - H3C/P3C": ("nozzle", "Hotend for 2.85 mm filament"),
            "High Flow Hotend - H3C/P3C": ("nozzle", "High flow hotend"),
            "Bambu Lab AMS 2 Pro": ("gear", "AMS 2 Pro"),
        }.items():
            self.assertEqual(order_parts.find_product(title), found, title)
        self.assertNotEqual((order_parts.find_product("AMS 3H") or ("",))[0], "gear")

    def test_an_a1_mini_is_another_printer(self):
        note, _ = self.note_and_fits("Hotend - A1 mini", "A1")
        self.assertIn("not the A1", note)
        self.assertEqual(self.note_and_fits("Hotend - A1", "A1"), ("", "A1"))

    def test_a1_and_lite_products_are_known(self):
        found = {title: order_parts.find_product(title) for title in (
            "Bambu Lab A1 Combo", "AMS lite", "Purge Wiper - A1", "Nozzle Wiping Pad",
            "AMS lite Rotary Spool Holder", "AMS lite Feeder Unit")}
        self.assertEqual(found["Bambu Lab A1 Combo"][0], "gear")
        self.assertEqual(found["AMS lite"], ("gear", "AMS lite"))
        self.assertEqual(found["Purge Wiper - A1"], ("care", "Purge wiper"))
        self.assertEqual(found["Nozzle Wiping Pad"], ("care", "Nozzle wiping pad"))
        self.assertEqual(found["AMS lite Rotary Spool Holder"], ("care", "AMS lite rotary spool holder"))
        self.assertEqual(found["AMS lite Feeder Unit"], ("care", "AMS lite feeder unit"))

    def test_the_a1s_two_wipers_are_told_apart(self):
        self.assertEqual(order_parts.find_product("Heatbed Nozzle Wiper - A1/A2L"), ("care", "Nozzle wiping pad"))
        self.assertEqual(order_parts.find_product("Purge Wiper - A1 Series"), ("care", "Purge wiper"))

    def test_the_a1s_ams_hub_is_an_accessory_and_not_an_ams(self):
        self.assertEqual(order_parts.find_product("AMS Hub - A1 Series")[0], "other")

    def test_a_p1s_combo_is_read_as_the_printer(self):
        self.assertEqual(order_parts.find_product("Bambu Lab P1S Combo")[0], "gear")



if __name__ == "__main__":
    unittest.main()
