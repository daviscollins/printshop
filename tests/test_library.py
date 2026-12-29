import support
from printshop import in_use
from printshop.common import today
from printshop.accessories import Accessories, fits_model, new_part
from printshop.library import Library
from printshop.order_import import OrderImport


class LibraryTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.library = Library(self.folder)

    def add(self, **fields):
        return self.library.find(self.library.edit({"line": "PLA Basic"} | fields)["id"])

    def test_edits_are_cleaned_up(self):
        spool = self.add(place="  Shelf ", hex=["#ff0000", "nonsense", "00FF0080"], left="1200", total="1000")
        self.assertEqual(spool["place"], "Shelf")
        self.assertEqual(spool["hex"], ["#FF0000", "#00FF00"])
        self.assertEqual(spool["left"], 1000)

    def test_bad_edits_change_nothing(self):
        spool = self.add(left=500)
        for fields in ({"left": -1}, {"price": "abc"}, {"link": "ftp://x"}, {"dried": "yesterday"}, {"line": ""}):
            with self.subTest(fields), self.assertRaises(ValueError):
                self.library.edit({"id": spool["id"]} | fields)
        self.assertEqual(self.library.find(spool["id"]), spool)

    def test_using_filament_opens_the_spool(self):
        spool = self.add(state="sealed")
        self.library.use({"id": spool["id"], "grams": "12.34"})
        self.assertEqual((spool["left"], spool["state"]), (987.7, "open"))
        self.library.use({"id": spool["id"], "grams": 5000})
        self.assertEqual(spool["left"], 0)

    def test_a_spool_is_in_one_slot(self):
        spool = self.add(state="sealed")
        self.library.assign_slot("0-1", spool["id"], None)
        self.library.assign_slot("0-2", spool["id"], None)
        self.assertEqual(self.library.data["slots"], {"0-2": spool["id"]})
        self.library.delete({"id": spool["id"]})
        self.assertEqual(self.library.data["slots"], {})

    def test_a_spool_is_finished_and_reopened(self):
        spool = self.add(color="White", left=40)
        self.add(color="White")
        self.add(color="White", state="ordered")
        self.add(color="Black")
        spool["empty"] = "2026-12-27"
        self.library.assign_slot("0-1", spool["id"], None)
        self.assertEqual(self.library.finish({"id": spool["id"]}), {"more": 1, "coming": 1})
        self.assertEqual((spool["state"], spool["left"], spool["empty"]), ("finished", 40, ""))
        self.assertEqual(spool["finished"], today())
        self.assertEqual(self.library.data["slots"], {})
        self.library.reopen({"id": spool["id"]})
        self.assertEqual((spool["state"], spool["finished"]), ("open", ""))

    def test_setting_the_status_dates_the_finish(self):
        spool = self.add(left=0)
        finished = self.library.find(self.library.edit({"id": spool["id"], "state": "finished"})["id"])
        self.assertEqual(finished["finished"], today())
        again = self.library.find(self.library.edit({"id": spool["id"], "state": "open"})["id"])
        self.assertEqual(again["finished"], "")

    def test_an_old_finished_spool_gets_no_made_up_date(self):
        spool = self.add(left=0)
        spool["state"] = "finished"
        del spool["finished"]
        self.library.edit({"id": spool["id"], "state": "finished", "note": "gone"})
        self.assertNotIn("finished", self.library.find(spool["id"]))

    def test_saying_some_is_left_stops_the_question(self):
        spool = self.add(left=30)
        spool["empty"] = "2026-12-27"
        self.library.edit({"id": spool["id"], "left": 30})
        self.assertEqual(self.library.find(spool["id"])["empty"], "")

    def test_is_saved_and_backed_up(self):
        self.add(color="Black")
        self.add(color="White")
        self.assertEqual([s["color"] for s in Library(self.folder).spools], ["Black", "White"])
        self.assertEqual(len(list((self.folder / "backups").iterdir())), 1)


class LooksTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.library = Library(self.folder)

    def add(self, **fields):
        body = {"brand": "Bambu Lab", "line": "PLA Silk", "color": "Dawn Radiance", "hex": ["#EC984C"]} | fields
        return self.library.edit(body)["id"]

    @property
    def looks(self):
        return self.library.data.get("looks", {})

    def test_a_look_is_saved_for_the_filament(self):
        look = {"hex": ["#ec984c", "#6CD4BC"], "split": True, "finish": "silk", "glitter": [], "shimmer": "#ffffff"}
        self.add(brand=" Bambu Lab ", look=look | {"surprise": 1})
        key = "bambu lab|pla silk|dawn radiance"
        self.assertEqual(list(self.looks), [key])
        self.assertEqual(self.looks[key], look | {"hex": ["#EC984C", "#6CD4BC"], "shimmer": "#FFFFFF"})

    def test_an_unnamed_filament_goes_by_its_colors(self):
        self.add(color="", look={"split": True})
        self.assertEqual(list(self.looks), ["bambu lab|pla silk|#ec984c"])

    def test_a_malformed_look_saves_nothing(self):
        for wrong in ({"hex": []}, {"hex": ["red"]}, {"glitter": ["#000000"] * 5}, {"split": "yes"},
                      {"finish": "shiny"}, {"specks": "#000000"}, "silk"):
            with self.assertRaises(ValueError):
                self.add(look=wrong)
        with self.assertRaises(ValueError):
            self.add(look={}, reset=True)
        self.assertEqual((self.library.spools, self.looks), ([], {}))

    def test_saving_without_a_look_leaves_it(self):
        spool = self.add(look={"split": True})
        self.library.edit({"id": spool, "note": "Nice"})
        self.assertEqual(list(self.looks.values()), [{"split": True}])

    def test_a_renamed_spool_leaves_the_look_behind(self):
        spool = self.add(look={"split": True})
        self.library.edit({"id": spool, "color": "South Beach"})
        self.assertEqual(list(self.looks), ["bambu lab|pla silk|dawn radiance"])

    def test_reset_gives_every_spool_the_makers_colors(self):
        first, other = self.add(look={"split": True}), self.add()
        self.library.edit({"id": first, "reset": True, "hex": ["#111111", "#222222"], "clear": False})
        self.assertEqual(self.looks, {})
        self.assertEqual(self.library.find(other)["hex"], ["#111111", "#222222"])


class AccessoriesTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.accessories = Accessories(Library(self.folder))

    def test_the_same_product_is_listed_once(self):
        nozzle = {"kind": "nozzle", "name": "Hotend", "size": "0.6", "material": "Brass"}
        self.accessories.edit(nozzle | {"qty": 2})
        self.accessories.edit(nozzle | {"qty": 1})
        self.assertEqual([p["qty"] for p in self.accessories.parts], [3])
        self.assertEqual(self.accessories.owned("nozzle", "0.6 mm hotend", "Brass", ""), {"have": 3, "coming": 0})

    def test_the_printer_holds_one_plate(self):
        self.accessories.edit({"kind": "plate", "name": "Smooth", "on": True})
        self.accessories.edit({"kind": "plate", "name": "Textured", "on": True})
        self.assertEqual([p["on"] for p in self.accessories.parts], [False, True])

    def test_arrived_parts_join_the_ones_here(self):
        for state in ("here", "ordered"):
            self.accessories.edit({"kind": "care", "name": "Glue stick", "state": state, "qty": 1})
        self.assertEqual(self.accessories.arrived({}), {"arrived": 1})
        self.assertEqual([(p["state"], p["qty"]) for p in self.accessories.parts], [("here", 2)])


    def test_a_wish_is_only_here_once_it_comes(self):
        sock = {"kind": "care", "name": "Silicone sock", "qty": 1}
        self.accessories.edit(sock)
        wish = self.accessories.edit(sock | {"state": "wishlist", "on": True})
        self.assertEqual(self.accessories.owned("care", "Silicone sock", "", ""), {"have": 1, "coming": 0})
        self.assertEqual(self.accessories.arrived({}), {"arrived": 0})
        self.assertEqual([p["state"] for p in self.accessories.parts], ["here", "wishlist"])
        self.assertFalse(any(p["on"] for p in self.accessories.parts))
        self.accessories.arrived(wish)
        self.assertEqual([(p["state"], p["qty"]) for p in self.accessories.parts], [("here", 2)])

    def test_an_ordered_wish_joins_the_ones_on_the_way(self):
        sock = {"kind": "care", "name": "Silicone sock", "qty": 1}
        self.accessories.edit(sock | {"state": "ordered"})
        wish = self.accessories.edit(sock | {"state": "wishlist"})
        self.accessories.edit(wish | {"state": "ordered"})
        self.assertEqual([(p["state"], p["qty"]) for p in self.accessories.parts], [("ordered", 2)])


class ModelTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.accessories = Accessories(Library(self.folder))
        self.model = "P2S"
        self.accessories.model = lambda: self.model

    @property
    def printers(self):
        return [(p["name"], p["on"], p.get("was_on", "")) for p in self.accessories.parts if p["kind"] == "gear"]

    @property
    def fitted(self):
        return [
            (p["kind"], p.get("fits", ""), p["on"], p.get("was_on", ""))
            for p in self.accessories.parts
            if p["kind"] in ("plate", "nozzle")
        ]

    def test_changing_model_swaps_the_printer_and_deletes_nothing(self):
        self.accessories.pick_ams("AMS 2 Pro")
        self.accessories.swap_printer("P2S")
        self.accessories.swap_printer("P1S", "P2S")
        self.assertEqual(
            self.printers, [("AMS 2 Pro", True, ""), ("Bambu Lab P2S", False, "P2S"), ("Bambu Lab P1S", True, "")]
        )
        self.accessories.swap_printer("P2S", "P1S")
        self.assertEqual(
            self.printers, [("AMS 2 Pro", True, ""), ("Bambu Lab P2S", True, ""), ("Bambu Lab P1S", False, "P1S")]
        )

    def test_a_first_pick_adds_the_printer_with_its_plate_and_hotend(self):
        self.accessories.swap_printer("P1S")
        self.assertEqual(self.printers, [("Bambu Lab P1S", True, "")])
        self.assertEqual(self.fitted, [("plate", "", True, ""), ("nozzle", "P1S", True, "")])
        self.assertEqual(self.accessories.parts[-1]["material"], "Stainless steel")

    def test_switching_back_puts_the_same_plate_and_hotend_on(self):
        self.accessories.swap_printer("P2S")
        for model, before in (("P1S", "P2S"), ("P2S", "P1S"), ("P1S", "P2S")):
            self.accessories.swap_printer(model, before)
        self.assertEqual(len(self.fitted), 4)  # one of each for each printer, however often it changes
        self.assertEqual([on for _, _, on, _ in self.fitted], [False, False, True, True])

    def test_the_rest_of_the_box_can_still_be_added(self):
        self.accessories.swap_printer("P2S")
        self.accessories.add_starter_kit({})
        names = [p["name"] for p in self.accessories.parts]
        self.assertEqual((names.count("Textured PEI plate"), names.count("Hotend")), (1, 1))
        self.assertIn("Silicone sock", names)

    def test_a_p1s_box(self):
        self.model = "P1S"
        self.accessories.add_starter_kit({})
        self.assertEqual(
            [(p["name"], p["material"], p["on"]) for p in self.accessories.parts],
            [
                ("Bambu Lab P1S", "", True),
                ("Textured PEI plate", "", True),
                ("Hotend", "Stainless steel", True),
                ("Unclogging pin", "", False),
            ],
        )

    def test_a_plate_removed_since_stays_off_when_switching_back(self):
        self.accessories.swap_printer("P1S")
        self.accessories.swap_printer("P2S", "P1S")
        plate = next(p for p in self.accessories.parts if p.get("was_on") == "P1S" and p["kind"] == "plate")
        self.accessories.delete({"id": plate["id"]})
        self.accessories.swap_printer("P1S", "P2S")
        self.assertEqual([p["on"] for p in self.accessories.parts if p["kind"] == "plate"], [False])

    def test_a_printer_that_names_no_model_goes_off_too(self):
        self.accessories.edit({"kind": "gear", "name": "Bambu Lab 3D Printer", "on": True, "qty": 1})
        self.accessories.swap_printer("P2S")
        self.accessories.swap_printer("P1S", "P2S")
        self.assertEqual([name for name, on, _ in self.printers if on], ["Bambu Lab P1S"])

    def test_an_ams_on_the_way_is_the_one_picked(self):
        self.accessories.edit({"kind": "gear", "name": "AMS 2 Pro", "state": "ordered", "qty": 1})
        self.accessories.pick_ams("AMS 2 Pro")
        self.assertEqual([(p["state"], p["on"]) for p in self.accessories.parts], [("here", True)])

    def test_another_ams_picked_takes_the_place_of_the_first(self):
        self.accessories.pick_ams("AMS")
        self.accessories.pick_ams("AMS 2 Pro", "AMS")
        self.assertEqual(self.printers, [("AMS", False, ""), ("AMS 2 Pro", True, "")])

    def test_hotends_for_different_printers_stay_apart(self):
        nozzle = {"kind": "nozzle", "name": "Hotend", "size": "0.4", "material": "Hardened steel", "qty": 1}
        self.accessories.parts.append({**new_part(**nozzle)})  # saved before there were models
        self.accessories.edit(nozzle)
        self.model = "P1S"
        self.accessories.edit(nozzle)
        self.assertEqual([(p.get("fits", ""), p["qty"]) for p in self.accessories.parts], [("", 2), ("P1S", 1)])


class SeveralPrintersTest(support.TestInFolder):
    """Accessories shared by a P2S, which is the first printer, a second P2S and an A1 mini."""

    MODELS = {"first": "P2S", "b": "P2S", "c": "A1 mini"}
    PLATE = {"kind": "plate", "name": "Smooth PEI plate", "surface": "smooth", "qty": 1}
    HOTEND = {"kind": "nozzle", "name": "Hotend", "size": "0.4", "material": "Hardened steel", "qty": 1}

    def setUp(self):
        super().setUp()
        self.accessories = Accessories(Library(self.folder))
        self.models = dict(self.MODELS)
        self.accessories.model = lambda printer="first": self.models[printer]

    def tearDown(self):
        for part in self.accessories.parts:
            count = sum(in_use.uses(part).values())
            self.assertLessEqual(count, part["qty"], part["name"])
            self.assertEqual(part["on"], count > 0, part["name"])

    def add(self, part, printer="first", **fields):
        return self.accessories.find(self.accessories.edit(part | fields, printer)["id"])

    def switch(self, part, on, printer):
        self.accessories.edit({"id": part["id"], "on": on}, printer)
        return self.uses(part)

    def uses(self, part):
        return in_use.uses(self.accessories.find(part["id"]))

    def used_by(self, printer):
        return sorted(p["name"] for p in self.accessories.parts if in_use.used(p, printer))

    def test_what_was_on_before_is_the_first_printers(self):
        plate = new_part(**self.PLATE, on=True)
        self.accessories.parts.append(plate)
        self.assertEqual(self.uses(plate), {"first": 1})
        self.accessories.edit({"id": plate["id"], "note": "scratched"}, "b")
        self.assertEqual(self.uses(plate), {"first": 1})
        self.assertNotIn("in_use", self.accessories.parts[0])

    def test_one_plate_moves_and_two_can_be_on_both(self):
        plate = self.add(self.PLATE, on=True)
        self.assertEqual(self.switch(plate, True, "b"), {"b": 1})
        self.accessories.edit({"id": plate["id"], "qty": 2}, "b")
        self.assertEqual(self.switch(plate, True, "first"), {"b": 1, "first": 1})
        self.assertEqual(self.switch(plate, False, "b"), {"first": 1})

    def test_putting_one_on_takes_off_only_that_printers(self):
        mine, theirs = self.add(self.PLATE, on=True), self.add(self.PLATE, "b", name="Cool Plate", on=True)
        other = self.add(self.PLATE, "b", name="Engineering plate", on=True)
        self.assertEqual([self.uses(p) for p in (mine, theirs, other)], [{"first": 1}, {}, {"b": 1}])

    def test_using_one_up_takes_it_off_where_it_was_used(self):
        plate = self.add(self.PLATE, on=True, qty=2)
        self.switch(plate, True, "b")
        self.accessories.use({"id": plate["id"]}, "b")
        self.assertEqual(self.uses(plate), {"first": 1})
        self.accessories.use({"id": plate["id"]}, "b")
        self.assertEqual(self.uses(plate), {})

    def test_what_a_printer_cannot_use_stays_where_it_is(self):
        self.models["b"] = "H3C"
        hotend, plate = self.add(self.HOTEND, on=True), self.add(self.PLATE, on=True)
        self.assertEqual(self.switch(plate, True, "c"), {"first": 1})
        self.assertEqual(self.switch(hotend, True, "b"), {"first": 1})
        lite = self.add({"kind": "gear", "name": "AMS lite", "qty": 1}, "c", on=True)
        self.assertEqual(self.switch(lite, True, "first"), {"c": 1})

    def test_two_nozzles_leave_the_others_hotend(self):
        self.models["first"] = "X2D"
        hotend = self.add(self.HOTEND, on=True, qty=3)
        self.assertEqual(self.switch(hotend, True, "b"), {"first": 2, "b": 1})
        self.accessories.use({"id": hotend["id"]})
        self.assertEqual(self.uses(hotend), {"first": 1, "b": 1})
        self.accessories.edit({"id": hotend["id"], "qty": 4}, "b")
        self.assertEqual(self.uses(hotend), {"first": 2, "b": 1})

    def test_changing_a_printers_model_leaves_the_others_things(self):
        self.accessories.swap_printer("P2S")
        self.accessories.pick_ams("AMS 2 Pro")
        self.accessories.swap_printer("P2S", printer="b")
        self.accessories.pick_ams("AMS 2 Pro", printer="b")
        before = self.used_by("first")
        self.assertEqual((before, len(before)), (self.used_by("b"), 4))
        self.models["b"] = "A1 mini"
        self.accessories.swap_printer("A1 mini", "P2S", "b")
        self.accessories.pick_ams("AMS lite", "AMS 2 Pro", "b")
        self.assertEqual(self.used_by("first"), before)
        self.assertEqual(self.used_by("b"), ["AMS lite", "Bambu Lab A1 mini", "Hotend", "Textured PEI plate"])
        self.models["b"] = "P2S"
        self.accessories.swap_printer("P2S", "A1 mini", "b")
        self.accessories.pick_ams("AMS 2 Pro", "AMS lite", "b")
        self.assertEqual((self.used_by("first"), self.used_by("b")), (before, before))
        self.assertEqual({p["name"]: p["qty"] for p in self.accessories.parts if p["on"]}, dict.fromkeys(before, 2))

    def test_a_second_printer_uses_what_was_listed_already(self):
        self.accessories.swap_printer("P2S")
        for part in self.accessories.parts:
            self.accessories.edit({"id": part["id"], "qty": 2})
        self.accessories.swap_printer("P2S", printer="b")
        self.assertEqual({p["qty"] for p in self.accessories.parts}, {2})
        self.assertEqual(self.used_by("first"), self.used_by("b"))

    def test_an_ams_plugged_in_is_that_printers(self):
        self.accessories.connected(["AMS HT"])
        self.accessories.connected(["AMS HT"], "b")
        (unit,) = self.accessories.parts
        self.assertEqual((unit["qty"], self.uses(unit)), (2, {"first": 1, "b": 1}))
        self.accessories.connected(["AMS HT"], "b")
        self.assertEqual(unit["qty"], 2)

    def test_an_ams_moved_to_the_other_printer_isnt_a_new_one(self):
        self.accessories.connected(["AMS HT", "AMS 2 Pro"])
        self.accessories.connected(["AMS 2 Pro"])
        self.accessories.connected(["AMS HT"], "b")
        self.assertEqual((self.used_by("first"), self.used_by("b")), (["AMS 2 Pro"], ["AMS HT"]))
        self.assertEqual({p["qty"] for p in self.accessories.parts}, {1})

    def test_a_lite_unplugs_boxed_units_only_from_its_own_printer(self):
        self.accessories.pick_ams("AMS 2 Pro")
        self.accessories.connected(["AMS lite"], "c")
        self.assertEqual((self.used_by("first"), self.used_by("c")), (["AMS 2 Pro"], ["AMS lite"]))

    def test_deleting_and_arriving_keep_the_count(self):
        plate = self.add(self.PLATE, on=True)
        coming = self.add(self.PLATE, state="ordered")
        self.accessories.arrived({"id": coming["id"]})
        self.assertEqual((plate["qty"], self.uses(plate)), (2, {"first": 1}))
        self.switch(plate, True, "b")
        self.accessories.delete({"id": plate["id"]})
        self.assertEqual(self.accessories.parts, [])

    def test_the_kit_is_for_the_printer_it_was_asked_for(self):
        self.accessories.swap_printer("P2S")
        self.accessories.swap_printer("A1 mini", printer="c")
        self.accessories.add_starter_kit({}, "c")
        self.assertIn("Came with the A1 mini.", {p["note"] for p in self.accessories.parts if p["kind"] == "care"})
        self.assertEqual(self.used_by("first"), ["Bambu Lab P2S", "Hotend", "Textured PEI plate"])

    def test_the_owner_says_what_it_is_for(self):
        glue = {"kind": "care", "name": "Glue", "qty": 1}
        part = self.add(glue, for_models=["A1 mini", "P2S"])
        self.assertEqual(part["for_models"], ["P2S", "A1 mini"])
        self.assertEqual([fits_model(part, m) for m in ("P2S", "A1 mini", "P1S")], [True, True, False])
        self.add(glue, for_models=["P1S"])
        self.assertEqual([p["qty"] for p in self.accessories.parts], [1, 1])
        self.add(glue)  # bought again, which says nothing about it
        self.assertEqual([p["qty"] for p in self.accessories.parts], [2, 1])
        self.accessories.edit({"id": part["id"], "for_models": None})
        self.assertNotIn("for_models", self.accessories.find(part["id"]))
        for wrong in (["P9"], "P2S", [1]):
            with self.assertRaisesRegex(ValueError, "Pick the printers"):
                self.accessories.edit({"id": part["id"], "for_models": wrong})


class ConnectedAmsTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.accessories = Accessories(Library(self.folder))

    def add(self, name, **fields):
        return self.accessories.edit({"kind": "gear", "name": name, "qty": 1} | fields)

    @property
    def gear(self):
        return [(p["name"], p["state"], p["qty"], p["on"]) for p in self.accessories.parts]

    def test_a_new_one_is_added_once(self):
        self.accessories.connected(["AMS 2 Pro", ""])
        self.assertEqual(self.gear, [("AMS 2 Pro", "here", 1, True)])
        self.accessories.delete({"id": self.accessories.parts[0]["id"]})
        self.accessories.connected(["AMS 2 Pro", ""])
        self.assertEqual(self.gear, [])

    def test_one_that_is_listed_already_changes_nothing(self):
        self.add("Bambu Lab AMS 2 Pro", on=True)
        self.add("My upstairs AMS", on=True)
        self.accessories.connected(["AMS 2 Pro"])
        self.accessories.connected(["AMS 2 Pro", "AMS"])
        self.assertEqual(len(self.gear), 2)

    def test_it_comes_out_of_storage(self):
        self.add("AMS HT")
        self.accessories.connected(["AMS HT"])
        self.assertEqual(self.gear, [("AMS HT", "here", 1, True)])

    def test_one_on_the_way_has_arrived(self):
        self.add("AMS 2 Pro", on=True)
        self.add("AMS HT", state="wishlist")
        self.add("AMS HT", state="ordered", qty=2)
        self.accessories.connected(["AMS 2 Pro", "AMS HT"])
        self.assertEqual(
            sorted(self.gear),
            [
                ("AMS 2 Pro", "here", 1, True),
                ("AMS HT", "here", 1, True),
                ("AMS HT", "ordered", 1, False),
                ("AMS HT", "wishlist", 1, False),
            ],
        )

    def test_a_second_one_of_the_same_model(self):
        self.accessories.connected(["AMS 2 Pro"])
        self.accessories.connected(["AMS 2 Pro", "AMS 2 Pro"])
        self.assertEqual(sum(qty for _, _, qty, _ in self.gear), 2)


class AmsLiteTest(support.TestInFolder):
    """A lite and a boxed AMS are never connected to one printer at once."""

    def setUp(self):
        super().setUp()
        self.accessories = Accessories(Library(self.folder))

    @property
    def gear(self):
        return sorted((p["name"], p["state"], p["on"]) for p in self.accessories.parts)

    def test_picking_a_lite_takes_the_others_off_and_the_reverse(self):
        self.accessories.pick_ams("AMS 2 Pro")
        self.accessories.connected(["AMS HT"])
        self.accessories.pick_ams("AMS lite")
        self.assertEqual([name for name, _, on in self.gear if on], ["AMS lite"])
        self.accessories.pick_ams("AMS 2 Pro", "AMS lite")
        self.assertEqual([name for name, _, on in self.gear if on], ["AMS 2 Pro"])

    def test_a_found_lite_is_listed_using_the_one_ordered(self):
        self.accessories.pick_ams("AMS")
        self.accessories.edit({"kind": "gear", "name": "AMS lite", "state": "ordered", "qty": 1})
        self.accessories.connected(["AMS lite"])
        self.assertEqual(self.gear, [("AMS", "here", False), ("AMS lite", "here", True)])


class A1PartsTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.accessories = Accessories(Library(self.folder))
        self.model = "A1"
        self.accessories.model = lambda: self.model

    def listed(self, *fields):
        return [tuple(p.get(f, "") for f in fields) for p in self.accessories.parts]

    def test_what_comes_in_an_a1s_box(self):
        self.accessories.add_starter_kit({})
        names = [p["name"] for p in self.accessories.parts]
        expected = ["Bambu Lab A1", "Textured PEI plate", "Hotend", "Purge wiper", "PTFE tube", "Unclogging pin"]
        expected += ["Nozzle wiping pad", "Scraper", "Lubricant oil", "Lubricant grease"]
        self.assertEqual(names, expected)
        self.assertEqual(dict(self.listed("name", "fits"))["Purge wiper"], "A1")

    def test_a_spare_that_differs_by_printer_records_which_one(self):
        sock = {"kind": "care", "name": "Silicone sock", "qty": 1}
        self.accessories.edit(sock)
        self.model = "P2S"
        self.accessories.edit(sock)  # counted together all the same
        self.accessories.edit({"kind": "care", "name": "Glue stick", "qty": 1})
        self.assertEqual(self.listed("name", "qty", "fits"), [("Silicone sock", 2, "A1"), ("Glue stick", 1, "")])
        self.accessories.edit({"id": self.accessories.parts[0]["id"], "note": "spare"})
        self.assertEqual(self.accessories.parts[0]["fits"], "A1")

    def test_a_change_of_model_stores_and_restores_the_ams(self):
        self.accessories.swap_printer("A1")
        self.accessories.pick_ams("AMS lite")
        self.accessories.connected(["AMS lite"])

        def on():
            return sorted(p["name"] for p in self.accessories.parts if p["kind"] == "gear" and p["on"])

        self.accessories.swap_printer("P2S", "A1")
        self.accessories.pick_ams("AMS 2 Pro", "AMS lite")
        self.assertEqual(on(), ["AMS 2 Pro", "Bambu Lab P2S"])
        self.assertNotIn("connected", self.accessories.library.data)
        self.accessories.swap_printer("A1", "P2S")
        self.assertEqual(on(), ["AMS lite", "Bambu Lab A1"])


    def test_an_ams_the_printer_cannot_take_goes_to_storage(self):
        self.model = "P2S"
        self.accessories.pick_ams("AMS 2 Pro")
        added = self.accessories.edit({"kind": "gear", "name": "AMS lite", "qty": 1, "on": True})
        lite = self.accessories.find(added["id"])
        self.assertFalse(lite["on"])
        self.accessories.edit({"id": lite["id"], "on": True})  # nor can it be set up afterwards
        self.assertFalse(self.accessories.find(lite["id"])["on"])
        self.assertEqual([p["name"] for p in self.accessories.parts if p["on"]], ["AMS 2 Pro"])

    def test_setting_up_a_lite_by_hand_takes_the_boxed_ones_off(self):
        self.accessories.pick_ams("AMS 2 Pro")
        self.accessories.edit({"kind": "gear", "name": "AMS lite", "qty": 1, "on": True})
        self.assertEqual([p["name"] for p in self.accessories.parts if p["on"]], ["AMS lite"])


class PlateSizeTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.accessories = Accessories(Library(self.folder))
        self.model = "A1"
        self.accessories.model = lambda: self.model

    def on(self, kind):
        return [(p.get("fits", ""), p.get("bed", "")) for p in self.accessories.parts if p["kind"] == kind and p["on"]]

    def swap(self, model):
        before, self.model = self.model, model
        self.accessories.swap_printer(model, before)

    def test_a_mini_shares_the_a1s_hotend_and_not_its_plate(self):
        self.accessories.swap_printer("A1")
        self.swap("A1 mini")
        self.assertEqual((self.on("nozzle"), self.on("plate")), ([("A1", "")], [("", "180")]))
        self.swap("A1")
        self.assertEqual((self.on("nozzle"), self.on("plate")), ([("A1", "")], [("", "")]))
        self.swap("P2S")
        self.swap("A1 mini")
        self.assertEqual((self.on("nozzle"), self.on("plate")), ([("A1", "")], [("", "180")]))

    def test_plates_of_two_sizes_are_counted_apart(self):
        plate = {"kind": "plate", "name": "Smooth PEI plate", "qty": 1}
        self.accessories.edit(plate)
        self.model = "A1 mini"
        self.accessories.edit(plate)
        self.assertEqual([(p.get("bed", ""), p["qty"]) for p in self.accessories.parts], [("", 1), ("180", 1)])
        big = self.accessories.parts[0]["id"]
        self.accessories.edit({"id": big, "on": True})
        self.assertFalse(self.accessories.find(big)["on"])

    def test_the_minis_box_and_the_a1s_cutter_with_a_lite(self):
        names = lambda: [p["name"] for p in self.accessories.parts if p["kind"] == "care"]
        self.model = "A1 mini"
        self.accessories.add_starter_kit({})
        self.assertEqual(
            names(), ["Purge wiper", "PTFE tube", "Unclogging pin", "Lubricant oil", "Lubricant grease", "Scraper"]
        )
        self.accessories.parts.clear()
        self.model = "A1"
        self.accessories.pick_ams("AMS lite")
        self.accessories.add_starter_kit({})
        self.assertIn("Filament cutter", names())
        self.assertIn("Nozzle wiping pad", names())


class TwoHotendTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.accessories = Accessories(Library(self.folder))
        self.model = "X2D"
        self.accessories.model = lambda: self.model

    def put_on(self, material, size="0.4"):
        body = {"kind": "nozzle", "name": "Hotend", "size": size, "material": material, "on": True}
        return self.accessories.edit(body)["id"]

    def swap(self, model):
        before, self.model = self.model, model
        self.accessories.swap_printer(model, before)

    @property
    def on(self):
        return sorted(p["material"].split()[0] for p in self.accessories.parts if p["kind"] == "nozzle" and p["on"])

    def test_two_stay_on_and_a_third_takes_off_the_oldest(self):
        first = self.put_on("Stainless steel")
        self.put_on("Hardened steel")
        self.assertEqual(self.on, ["Hardened", "Stainless"])
        self.put_on("Tungsten carbide")
        self.assertEqual(self.on, ["Hardened", "Tungsten"])
        self.accessories.edit({"id": first, "note": "still off"})
        self.assertEqual(self.on, ["Hardened", "Tungsten"])

    def test_another_size_takes_the_others_off(self):
        self.put_on("Stainless steel")
        self.put_on("Hardened steel")
        self.put_on("Tungsten carbide", size="0.6")
        self.assertEqual(self.on, ["Tungsten"])

    def test_a_p2s_keeps_the_newest_and_an_x2d_gets_both_back(self):
        self.put_on("Stainless steel")
        self.put_on("Hardened steel")
        self.swap("P2S")
        self.assertEqual(self.on, ["Hardened"])
        self.swap("X2D")
        self.assertEqual(self.on, ["Hardened", "Stainless"])

    def test_the_box_has_two_cutters_and_three_hotends_in_one_entry_each(self):
        self.accessories.swap_printer("X2D")
        self.accessories.add_starter_kit({})
        counts = {p["name"]: p["qty"] for p in self.accessories.parts}
        self.assertEqual((counts["Hotend"], counts["Filament cutter"], counts["Flow blocker"]), (3, 2, 1))
        names = [p["name"] for p in self.accessories.parts]
        self.assertEqual(len(names), len(set(names)))


class OrderImportTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.library = Library(self.folder)
        self.orders = OrderImport(self.library, Accessories(self.library))

    def test_adds_spools_and_parts(self):
        items = [
            {"line": "PETG Basic", "color": "Black", "qty": 2, "total": 1000, "refill": True},
            {"part": "nozzle", "line": "0.6 mm hotend", "color": "Hardened steel", "qty": 1},
            {"line": "PLA Basic", "color": "Red", "qty": 0},
        ]
        order = {"items": items, "orders": ["US123"], "date": "2026-02-03", "state": "ordered"}
        self.assertEqual(self.orders.add(order), {"added": 2, "parts": 1, "wishes": 0})
        spool = self.library.spools[0]
        self.assertEqual((spool["type"], spool["state"]), ("PETG", "ordered"))
        self.assertEqual(spool["note"], "Refill. Order US123, 2026-02-03.")
        self.assertEqual(self.library.data["parts"][0]["material"], "Hardened steel")

        again = self.orders.annotate({"order": "US123", "items": [items[0] | {"hex": []}]})
        self.assertEqual((again["before"]["spools"], again["items"][0]["coming"]), (2, 2))

    def test_an_order_grants_wishes(self):
        wishes = self.orders.accessories
        plate = {"kind": "plate", "name": "3D Effect plate", "surface": "holographic", "state": "wishlist"}
        wishes.edit(plate | {"finish": "Galaxy", "link": "https://example.com", "note": "For the lamp"})
        wishes.edit(plate | {"finish": "Starry"})
        wishes.edit({"kind": "care", "name": "Silicone sock", "state": "wishlist", "qty": 3})
        hotend = {"kind": "nozzle", "name": "Hotend", "size": "0.4", "state": "wishlist"}
        wishes.edit(hotend | {"material": "Tungsten carbide"})
        items = [
            {"part": "plate", "line": "3D Effect Plate", "color": "Galaxy / 256 mm", "qty": 1},
            {"part": "care", "line": "Silicone sock", "color": "for P2S", "qty": 2},
            {"part": "nozzle", "line": "0.4 mm hotend", "color": "Hardened steel", "qty": 1},
        ]
        self.assertEqual(self.orders.add({"items": items, "state": "ordered"})["wishes"], 3)
        left = [(p["name"], p["finish"], p["qty"]) for p in wishes.parts if p["state"] == "wishlist"]
        self.assertEqual(left, [("3D Effect plate", "Starry", 1), ("Silicone sock", "", 1), ("Hotend", "", 1)])
        bought = next(p for p in wishes.parts if p["state"] == "ordered" and p["kind"] == "plate")
        self.assertEqual((bought["link"], bought["note"]), ("https://example.com", "For the lamp"))

    def test_refuses_nothing_and_too_much(self):
        for items in ([], [{"line": "PLA Basic", "qty": 99}] * 4):
            with self.assertRaises(ValueError):
                self.orders.add({"items": items})
