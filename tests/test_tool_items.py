import json
from unittest import mock

import support
from printshop import printer, tool_items
from printshop.accessories import Accessories
from printshop.library import Library
from printshop.settings import Settings
from printshop.state import Shop


class ToolItemsTest(support.TestInFolder):
    """Tools as accessories, each an item of its own, kept in step with a printer's rack."""

    def setUp(self):
        super().setUp()
        self.accessories = Accessories(Library(self.folder))
        self.model = ""
        self.accessories.model = lambda: self.model

    def pick(self, model):
        before, self.model = self.model, model
        self.accessories.swap_printer(model, before)

    def report(self, tool=None, **more):
        """Passes on a report from the printer, as printer.py does."""
        follower = printer.Printer(self.folder, None, self.accessories, None, mock.Mock(), None)
        follower.model = self.model
        report = json.loads(json.dumps(support.rack_report(self.model, tool, **more)))
        printer.merge_report(follower.state, report)
        follower.follow_rack(report)

    @property
    def tools(self):
        return [p for p in self.accessories.parts if p["kind"] == "tool"]

    @property
    def rack(self):
        """{position: the note of the tool there}, which is how these tests tell them apart"""
        return {p["position"]: p["note"] for p in sorted(self.tools, key=lambda p: p.get("position", 0)) if p["on"]}

    def name_them(self):
        for part in self.tools:
            part["note"] = f"was {part['position']}"

    def at(self, position):
        return next(p for p in self.tools if p["on"] and p["position"] == position)

    # ── with a report ──

    def test_the_box_and_the_first_report_are_the_same_tools(self):
        for model, count in (("H3C", 9), ("P3C", 5)):
            for kit_first in (True, False):
                with self.subTest(model, kit_first=kit_first):
                    self.setUp()
                    self.model = model
                    steps = [lambda: self.accessories.add_starter_kit({}), lambda: self.report(fitted=range(1, count + 1))]
                    for step in steps if kit_first else reversed(steps):
                        step()
                    self.assertEqual(sorted(self.rack), list(range(1, count + 1)))
                    self.assertEqual(len(self.tools), count)
                    self.assertEqual({p["sn"] for p in self.tools}, {f"TOOL{n}" for n in range(1, count + 1)})

    def test_two_that_swapped_places_keep_their_notes(self):
        self.pick("H3C")
        self.report()
        self.name_them()
        self.report(t1={"sn": "TOOL2"}, t2={"sn": "TOOL1"})
        self.assertEqual((self.rack[1], self.rack[2], len(self.tools)), ("was 2", "was 1", 9))

    def test_a_new_serial_number_in_a_position_is_the_tool_that_was_there(self):
        self.pick("P3C")
        self.report(fitted=range(1, 6))
        self.name_them()
        self.report(fitted=range(1, 6), t3={"sn": "NEW", "diameter": 0.6, "type": "HH05"})
        third = self.at(3)
        self.assertEqual((third["note"], third["sn"], third["size"]), ("was 3", "NEW", "0.6"))
        self.assertEqual((third["material"], third["detail"], len(self.tools)), ("Tungsten carbide", "High flow", 5))

    def test_without_serial_numbers_it_goes_by_position(self):
        self.pick("P3C")
        for serial in ("", "N/A", "0000", None):
            unnamed = {f"t{n}": {"sn": serial} for n in range(1, 6)}
            self.report(fitted=range(1, 6), **unnamed)
        self.assertEqual((sorted(self.rack), len(self.tools)), ([1, 2, 3, 4, 5], 5))
        self.assertFalse(any("sn" in p for p in self.tools))

    def test_a_sixth_is_the_spare_then_the_one_on_the_way_then_a_new_one(self):
        self.pick("P3C")
        self.report(fitted=range(1, 6))
        for state in ("ordered", "here"):
            self.accessories.edit({"kind": "tool", "name": "PrintTool", "state": state, "note": state})
        self.report(fitted=range(1, 7))
        self.assertEqual((self.rack[6], len(self.tools)), ("here", 7))
        self.report(fitted=range(1, 8))
        self.assertEqual((self.rack[7], len(self.tools)), ("ordered", 7))
        self.accessories.delete({"id": self.at(7)["id"]})
        self.report(fitted=range(1, 7))
        self.report(fitted=range(1, 8))
        self.assertIn("Found on the printer", self.rack[7])

    def test_one_taken_out_keeps_its_notes_and_hours_and_comes_back(self):
        self.pick("H3C")
        self.report()
        self.name_them()
        self.report(fitted=[1, 2, 3, 4, 6, 7, 8, 9])
        (out,) = [p for p in self.tools if not p["on"]]
        self.assertEqual((out["note"], out["hours"], out["sn"]), ("was 5", 5, "TOOL5"))
        self.assertNotIn("position", out)
        self.report()
        self.assertEqual((self.rack[5], len(self.tools)), ("was 5", 9))

    def test_a_loose_one_without_a_serial_number_has_no_hours_until_it_is_back(self):
        unnamed = {f"t{n}": {"sn": "N/A"} for n in range(1, 10)}
        self.pick("H3C")
        self.report(**unnamed)
        self.name_them()
        self.report(fitted=range(2, 10), **unnamed)  # taken out
        self.accessories.edit({"id": self.at(2)["id"], "on": False})  # by hand
        self.accessories.edit({"id": self.at(4)["id"], "on": True, "position": 3})  # in place of another
        loose = [p for p in self.tools if not p["on"]]
        self.assertEqual([p["note"] for p in loose], ["was 1", "was 2", "was 3"])
        self.assertFalse(any("hours" in p for p in loose))
        self.report(**unnamed)
        self.assertEqual({n: self.at(n)["hours"] for n in (1, 3, 9)}, {1: 1, 3: 3, 9: 9})
        self.pick("P2S")
        self.assertFalse(any("hours" in p for p in self.tools))

    def test_one_moved_to_an_empty_position(self):
        self.pick("P3C")
        self.report(fitted=range(1, 6))
        self.name_them()
        self.report(fitted=[1, 2, 3, 4, 7], t7={"sn": "TOOL5"})
        self.assertEqual((sorted(self.rack), self.rack[7]), ([1, 2, 3, 4, 7], "was 5"))

    def test_what_is_done_by_hand_stays_until_the_printer_says_something_new(self):
        self.pick("H3C")
        self.report()
        self.accessories.delete({"id": self.at(9)["id"]})
        self.accessories.edit({"id": self.at(8)["id"], "on": False})
        self.report()
        self.assertEqual(sorted(self.rack), [1, 2, 3, 4, 5, 6, 7])
        self.report(t9={"sn": "OTHER"})
        self.assertEqual(sorted(self.rack), [1, 2, 3, 4, 5, 6, 7, 9])

    def test_nothing_is_concluded_during_a_print_or_a_tool_change(self):
        self.pick("H3C")
        self.report()
        self.report(3, fitted=[1, 2, 3])
        moving = support.rack_tools("H3C", fitted=[1, 2, 3]) | {"src_id": 16, "tar_id": 17}
        with mock.patch.object(support, "rack_tools", lambda *_, **__: moving):
            self.report()
        self.assertEqual(len(self.rack), 9)

    def test_a_position_nobody_described_changes_nothing(self):
        self.pick("P3C")
        self.report(fitted=range(1, 6))
        found = [{"n": 1, "fitted": True, "sn": "TOOL1", "kind": "print", "size": "0.4", "made": "", "flow": ""}]
        self.accessories.follow_tools("P3C", [found[0] | {"thick": False, "hours": 1}])
        self.assertEqual(len(self.rack), 5)

    def test_hours_are_saved_when_they_differ_and_not_on_every_report(self):
        self.pick("H3C")
        self.report()
        self.assertEqual(self.at(2)["hours"], 2)
        with mock.patch.object(self.accessories.library, "save") as save:
            self.report()
            self.report(2, t2={"p_t": 9000})
            save.assert_not_called()
            self.report(t2={"p_t": 10800})
            save.assert_called_once()
        self.assertEqual(self.at(2)["hours"], 3)

    def test_a_cutter_is_not_a_print_tool(self):
        self.pick("P3C")
        self.accessories.edit({"kind": "tool", "name": "PrintTool"})
        self.report(fitted=range(1, 7), t6={"type": "CS00"})
        self.assertEqual([(p["name"], p["on"]) for p in self.tools][5:], [("PrintTool", False), ("CutTool", True)])

    def test_a_report_from_the_printer_before_is_ignored(self):
        self.pick("H3C")
        self.accessories.follow_tools("P3C", [{"n": 1, "fitted": False}])
        self.assertEqual(len(self.rack), 9)

    def test_a_serial_number_is_sent_to_nobody(self):
        self.pick("H3C")
        self.report()
        follower = mock.Mock(view=lambda: {"status": "off"}, care_view=lambda *_: {"longest": None, "tasks": []})
        shop = Shop(
            library=self.accessories.library,
            accessories=self.accessories,
            order_import=None,
            printers=mock.Mock(listed=lambda: [({"id": "first", "name": "H3C"}, follower)]),
            account=mock.Mock(view=dict),
            projects=mock.Mock(**{"prints.last.return_value": None, "prints.copy.return_value": []}),
            care=None,
            auth=None,
            settings=Settings(self.folder),
            setup=mock.Mock(model=lambda _: "H3C", found=lambda _: "", **{"printers.removed.return_value": []}),
            updates=mock.Mock(**{"state.return_value": {}}),
        )
        for state in (shop.state(), shop.guest_state()):
            self.assertEqual(sum(p["kind"] == "tool" for p in state["parts"]), 9)
            self.assertNotIn("TOOL", json.dumps(state))
            self.assertFalse(any("sn" in part for part in state["parts"]))
        self.assertTrue(all(tool["sn"] for tool in self.tools))

    # ── by hand ──

    def test_any_mix_of_sizes_stays_on_and_none_are_counted_together(self):
        self.pick("P3C")
        for size in ("0.2", "0.4"):
            self.accessories.edit({"kind": "tool", "name": "PrintTool", "size": size, "on": True, "qty": 3})
        self.assertEqual(sorted(self.rack), [1, 2, 3, 4, 5, 6, 7])
        self.assertEqual({p["qty"] for p in self.tools}, {1})

    def test_a_full_rack_asks_which_position(self):
        self.pick("H3C")
        self.name_them()
        new = {"kind": "tool", "name": "PrintTool", "size": "0.6", "on": True, "note": "new"}
        with self.assertRaisesRegex(ValueError, "All 9 slots are taken"):
            self.accessories.edit(new)
        self.assertEqual(len(self.tools), 9)
        self.accessories.edit(new | {"position": 4})
        self.assertEqual((self.rack[4], len(self.rack), len(self.tools)), ("new", 9, 10))
        with self.assertRaisesRegex(ValueError, "position"):
            self.accessories.edit(new | {"position": 10})

    def test_one_moves_by_hand(self):
        self.pick("P3C")
        self.accessories.edit({"id": self.at(1)["id"], "position": 7})
        self.assertEqual(sorted(self.rack), [2, 3, 4, 5, 7])

    def test_a_tool_of_the_other_printer_stays_off(self):
        self.pick("H3C")
        self.accessories.edit({"kind": "tool", "name": "PrintTool", "fits": "P3C", "on": True, "position": 1})
        self.assertEqual((self.tools[-1]["on"], len(self.rack)), (False, 9))

    def test_spare_hotends_are_never_on(self):
        self.pick("H3C")
        self.accessories.edit({"kind": "nozzle", "name": "Hotend", "size": "0.6", "material": "Hardened steel", "on": True})
        (hotend,) = [p for p in self.accessories.parts if p["kind"] == "nozzle"]
        self.assertEqual((hotend["on"], hotend["fits"], len(self.rack)), (False, "H3C", 9))

    def test_to_another_printer_and_back(self):
        self.pick("H3C")
        self.report()
        self.name_them()
        self.accessories.edit({"id": self.at(3)["id"], "on": False})
        self.pick("P2S")
        self.assertEqual(self.rack, {})
        self.pick("H3C")
        self.assertEqual(self.rack, {n: f"was {n}" for n in (1, 2, 4, 5, 6, 7, 8, 9)})
        self.pick("P3C")
        self.assertEqual((sorted(self.rack), {p["fits"] for p in self.tools if p["on"]}), ([1, 2, 3, 4, 5], {"P3C"}))

    def test_external_units_wait_in_storage_until_they_are_reported(self):
        self.pick("P2S")
        self.accessories.edit({"kind": "gear", "name": "AMS 2 Pro", "on": True})
        self.accessories.edit({"kind": "gear", "name": "AMS HT", "on": True})
        units = lambda: [p["on"] for p in self.accessories.parts if "AMS" in p["name"]]  # noqa: E731
        self.pick("H3C")
        self.assertEqual(units(), [False, False])
        self.accessories.connected(["AMS HT"])
        self.assertEqual(units(), [False, True])
        self.pick("P2S")
        self.assertEqual(units(), [True, True])

    def test_two_of_a_model_each_have_a_rack(self):
        self.accessories.model = lambda printer="first": "P3C"
        found = lambda *serials: [  # noqa: E731
            {"n": n, "fitted": bool(sn), "sn": sn, "kind": "print", "size": "0.4", "made": "", "flow": "", "thick": False}
            | {"hours": len(sn) * 10 + n}
            for n, sn in enumerate(serials, 1)
        ]
        racks = lambda: [  # noqa: E731
            {at: (p["sn"], p["hours"]) for at, p in tool_items.in_rack(self.accessories.parts, printer).items()}
            for printer in ("first", "b")
        ]
        self.accessories.follow_tools("P3C", found("A", "B"))
        self.accessories.follow_tools("P3C", found("CC", "DD"), "b")
        self.assertEqual(racks(), [{1: ("A", 11), 2: ("B", 12)}, {1: ("CC", 21), 2: ("DD", 22)}])
        # one is moved over, and the printer it's in now says so first
        self.accessories.follow_tools("P3C", found("CC", "DD", "B"), "b")
        self.accessories.follow_tools("P3C", found("A", ""))
        self.assertEqual(racks(), [{1: ("A", 11)}, {1: ("CC", 21), 2: ("DD", 22), 3: ("B", 13)}])
        self.accessories.edit({"kind": "tool", "name": "PrintTool", "on": True})
        self.assertEqual((sorted(racks_at := tool_items.in_rack(self.accessories.parts, "first")), len(self.tools)), ([1, 2], 5))
        self.accessories.edit({"id": racks_at[1]["id"], "note": "sharp", "on": False}, "b")
        self.assertEqual(sorted(tool_items.in_rack(self.accessories.parts, "first")), [1, 2])

    def test_what_comes_in_the_box(self):
        self.model = "H3C"
        self.accessories.add_starter_kit({})
        thick = [p["position"] for p in self.tools if p["for_thick"]]
        self.assertEqual((thick, {p["size"] for p in self.tools}), ([8], {"0.4"}))
        others = {p["name"]: p["qty"] for p in self.accessories.parts if p["kind"] in ("care", "plate")}
        self.assertEqual((others["FEP tube"], others["Desiccant"], others["Grease for Toolhead"]), (3, 4, 1))
        (plate,) = [p for p in self.accessories.parts if p["kind"] == "plate"]
        self.assertEqual((plate["bed"], plate["on"]), ("330", True))

    def test_a_part_that_is_no_tool_after_all_forgets_what_only_tools_have(self):
        self.pick("P3C")
        part = self.at(5)
        self.accessories.edit({"id": part["id"], "kind": "other"})
        (part,) = [p for p in self.accessories.parts if p["id"] == part["id"]]
        self.assertFalse({"position", "for_thick", "hours", "sn"} & set(part))

    def test_wishes_and_orders_count_tools_apart_from_their_material(self):
        self.pick("P3C")
        self.report(fitted=range(1, 6))
        owned = self.accessories.owned("tool", "PrintTool", "", "0.4", "P3C")
        self.assertEqual(owned, {"have": 5, "coming": 0})
        self.assertEqual(self.accessories.owned("tool", "PrintTool", "", "0.4", "H3C")["have"], 0)
