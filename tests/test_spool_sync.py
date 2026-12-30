import support
from printshop import printer, spool_sync
from printshop.library import Library, new_spool
from printshop.state import find_loaded

BLACK = {"line": "PLA Basic", "color": "Black", "hex": ["#000000"]}


def tray(**fields):
    base = {"loaded": True, "rfid": "", "type": "PLA", "clear": False, "total": 1000, "left": None}
    return base | BLACK | fields


def entry(**fields):
    """A spool in Bambu's Filament Manager."""
    base = {"id": 1, "filamentName": "Bambu PLA Basic @BBL", "filamentType": "PLA", "filamentVendor": "Bambu Lab"}
    return base | {"color": "000000FF", "netWeight": 1000, "totalNetWeight": 1000} | fields


class SpoolSyncTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.library = Library(self.folder)

    def add(self, **fields):
        spool = new_spool(brand="Bambu Lab", **(BLACK | fields))
        self.library.spools.append(spool)
        return spool

    def test_a_look_survives_syncing_and_doesnt_change_matching(self):
        spool = self.add(color="Black", rfid="AA" * 16, left=800)
        self.library.edit({"id": spool["id"], "look": {"hex": ["#FF0000"]}})
        looks = dict(self.library.data["looks"])
        spool_sync.from_printer(self.library, {"0-0": tray(rfid="AA" * 16, left=700)})
        spool_sync.from_cloud(self.library, [entry(RFID="AA" * 16, netWeight=600)])
        self.assertEqual(self.library.data["looks"], looks)
        self.assertEqual([s["hex"] for s in self.library.spools], [["#000000"]])

    def test_syncing_never_finishes_or_reopens_a_spool(self):
        spool = self.add(rfid="AA" * 16, left=800)
        spool_sync.from_printer(self.library, {"0-0": tray(rfid="AA" * 16, left=0)})
        spool["left"] = 40
        self.library.finish({"id": spool["id"]})
        for left in (30, 0):  # still in the slot
            spool_sync.from_printer(self.library, {"0-0": tray(rfid="AA" * 16, left=left)})
        spool_sync.from_cloud(self.library, [entry(RFID="AA" * 16, netWeight=900)])
        self.assertEqual((spool["state"], spool["left"]), ("finished", 40))

    def test_a_finished_spool_put_back_with_filament_reopens(self):
        spool = self.add(rfid="AA" * 16, left=40)
        self.library.finish({"id": spool["id"]})
        spool_sync.from_printer(self.library, {"0-0": {"loaded": False}})
        spool_sync.from_printer(self.library, {"0-0": tray(rfid="AA" * 16, left=0)})
        self.assertEqual(spool["state"], "finished")
        spool_sync.from_printer(self.library, {"0-0": tray(rfid="AA" * 16, left=40)})
        self.assertEqual((spool["state"], spool["finished"]), ("open", ""))

    def test_a_run_out_is_noted_until_it_is_loaded_again(self):
        spool = self.add(rfid="AA" * 16, left=30)
        spool_sync.ran_out(self.library, [spool["id"]])
        self.assertTrue(spool["empty"])
        spool_sync.from_printer(self.library, {"0-0": tray(rfid="AA" * 16, left=30)})
        self.assertEqual(spool["empty"], "")

    def test_filament_used_comes_off_from_what_a_p1s_reports(self):
        for ams, info in (("original AMS", {}), ("AMS 2 Pro", {"info": "1003"})):
            with self.subTest(ams):
                self.library.data["spools"].clear()
                spool = self.add(rfid="AA" * 16, left=800)
                state = {}
                full = {"id": "0", "tray_type": "PLA", "tray_uuid": "AA" * 16, "tray_weight": "1000", "remain": 80}
                changes = [
                    {"tray_exist_bits": "1", "ams": [{"id": "0", "tray": [full]} | info]},
                    {"ams": [{"id": "0", "tray": [{"id": "0", "remain": 75}]}]},
                ]
                for change in changes:
                    printer.merge_report(state, {"ams": change}, partial=True)
                    tray = state["ams"]["ams"]["0"]["tray"]["0"]
                    spool_sync.from_printer(self.library, {"0-0": printer.parse_tray(tray, True)})
                self.assertEqual(spool["left"], 750)

    def test_filament_used_comes_off_from_what_an_a1_and_lite_report(self):
        for ams, info in (("original AMS", {}), ("AMS 2 Pro", {"info": "1003"})):
            with self.subTest(ams):
                self.library.data["spools"].clear()
                spool = self.add(rfid="AA" * 16, left=800)
                state = {}
                full = {"id": "0", "tray_type": "PLA", "tray_uuid": "AA" * 16, "tray_weight": "1000", "remain": 80}
                changes = [
                    {"tray_exist_bits": "1", "ams": [{"id": "0", "tray": [full]} | info]},
                    {"ams": [{"id": "0", "tray": [{"id": "0", "remain": 75}]}]},
                ]
                for change in changes:
                    printer.merge_report(state, {"ams": change}, partial=True)
                    tray = state["ams"]["ams"]["0"]["tray"]["0"]
                    spool_sync.from_printer(self.library, {"0-0": printer.parse_tray(tray, True)})
                self.assertEqual(spool["left"], 750)

    def follow(self, model, state, report):
        """What the library hears of a report from a printer with an AMS of its own. Returns its slots."""
        printer.merge_report(state, report)
        trays = printer.read_trays(state["ams"])
        spool_sync.from_printer(self.library, trays)
        return trays

    def test_filament_used_comes_off_in_every_slot_of_a_built_in_ams(self):
        for model, (unit, _, count, _) in support.RACKS.items():
            with self.subTest(model):
                self.library.data["spools"].clear()
                spools = [self.add(rfid=f"{n + 1:032X}", left=500) for n in range(count)]
                state, every = {}, range(1, count + 1)
                self.follow(model, state, support.rack_report(model, loaded=every))
                for n in range(count):
                    changed = {"id": str(unit), "tray": [{"id": str(n), "remain": 40}]}
                    self.follow(model, state, {"ams": {"ams": [changed]}})
                self.assertEqual([spool["left"] for spool in spools], [400] * count)

    def test_with_several_printers_bambus_app_has_to_say_which(self):
        spool, one, two = self.add(cloud_id=1), {"id": "first", "serial": "S1"}, {"id": "b2", "serial": "S2"}
        placed = entry(inPrinter=True, amsId=0, slotId=1)
        for printers, more, expected in (
            ([], {}, "0-1"),
            ([one], {}, "0-1"),
            ([one, two], {}, ""),
            ([one, two], {"deviceId": "S3"}, ""),
            ([one, two], {"deviceId": "S1"}, "0-1"),
            ([one, two], {"deviceId": "S2"}, "b2/0-1"),
        ):
            with self.subTest(printers=printers, more=more):
                spool_sync.from_cloud(self.library, [placed | more], printers)
                self.assertEqual(spool["mount"], expected)

    def test_a_built_in_slot_without_a_tag_is_set_by_hand(self):
        spool, slot = self.add(), "33-6"
        report = support.rack_report("P3C", loaded=[7])
        for tray in report["ams"]["ams"][0]["tray"]:
            tray.pop("tray_uuid", None)
        state = {}
        trays = self.follow("P3C", state, report)
        self.library.assign_slot(slot, spool["id"], trays[slot])
        trays = self.follow("P3C", state, report)
        self.assertEqual(find_loaded(trays[slot] | {"id": slot}, "", self.library.data), spool["id"])
        # A P3C can say a spool is still there once it's taken out: clearing the slot by hand lasts
        self.library.assign_slot(slot, None, trays[slot])
        trays = self.follow("P3C", state, report)
        self.assertTrue(trays[slot]["loaded"])
        self.assertIsNone(find_loaded(trays[slot] | {"id": slot}, "", self.library.data))

    def test_a_new_tag_takes_over_the_spool_that_was_ordered(self):
        ordered = self.add(state="ordered", note="Order US123.")
        spool_sync.from_printer(self.library, {"0-0": tray(rfid="AA", left=1000)})
        self.assertEqual(self.library.spools, [ordered])
        self.assertEqual((ordered["rfid"], ordered["state"]), ("AA", "open"))

    def test_an_opened_spool_with_a_different_weight_is_another_one(self):
        self.add(state="open", left=300)
        spool_sync.from_printer(self.library, {"0-0": tray(rfid="AA", left=900)})
        self.assertEqual([s["left"] for s in self.library.spools], [300, 900])

    def test_a_spool_weighed_by_hand_keeps_its_weight(self):
        spool = self.add(rfid="AA", left=640, weighed="2026-01-01", seen={"printer": 700})
        for reported, left in ((650, 590), (650, 590), (900, 590), (880, 570)):  # used 50, 0, 0 and 20
            self.report(reported)
            self.assertEqual((spool["left"], spool["weighed"]), (left, "2026-01-01"))

    def report(self, left):
        spool_sync.from_printer(self.library, {"0-0": tray(rfid="AA", left=left)})

    def test_an_old_estimate_that_comes_back_is_not_believed(self):
        for what, reports in {
            "used from then on": ((1000, 930), (990, 920), (950, 880), (950, 880)),
            "corrected at once": ((1000, 930), (930, 930), (900, 900)),
            "corrected after some use": ((1000, 930), (980, 910), (910, 910), (890, 890)),
            "corrected, and some was used": ((1000, 930), (900, 900), (890, 890)),
            "back twice": ((1000, 930), (960, 890), (1000, 890), (970, 860), (860, 860)),
            "wobbles meanwhile": ((1000, 930), (980, 910), (990, 910), (980, 910), (970, 900)),
        }.items():
            with self.subTest(what):
                self.library.data["spools"].clear()
                spool = self.add(rfid="AA", left=930, seen={"printer": 930})
                for reported, left in reports:
                    self.report(reported)
                    self.assertEqual(spool["left"], left)

    def test_a_correction_leaves_a_weighed_spool_alone(self):
        spool = self.add(rfid="AA", left=640, weighed="2026-01-01", seen={"printer": 700})
        for reported, left in ((800, 640), (700, 640), (690, 630)):
            self.report(reported)
            self.assertEqual((spool["left"], spool["weighed"]), (left, "2026-01-01"))

    def test_an_old_estimate_can_come_back_through_bambus_account(self):
        spool = self.add(rfid="AA", cloud_id=1, left=580, seen={"printer": 580, "cloud": 650})
        self.report(760)
        for weight in (760, 740):
            spool_sync.from_cloud(self.library, [entry(RFID="AA", netWeight=weight)])
            self.assertEqual(spool["left"], 580)

    def test_what_a_print_used_leaves_out_an_old_estimate(self):
        spool = self.add(rfid="AA", left=930, seen={"printer": 930})
        follower = printer.Printer(self.folder, self.library, None, None, None, None)
        for reported, counted in ((930, 930), (1000, 930), (980, 910), (900, 900)):
            self.report(reported)
            self.assertEqual(follower.weights({"0-0": tray(rfid="AA", left=reported)}), {spool["id"]: counted})

    def test_a_weight_corrected_in_bambus_app_counts(self):
        spool = self.add(rfid="AA", cloud_id=1, left=580, seen={"printer": 580, "cloud": 580})
        spool_sync.from_cloud(self.library, [entry(RFID="AA", netWeight=700)])
        self.assertEqual(spool["left"], 700)

    def test_a_used_up_spool_that_is_put_back_has_what_the_printer_says(self):
        for finish in (lambda spool: self.library.finish({"id": spool["id"]}), self.run_out):
            with self.subTest(finish):
                self.library.data["spools"].clear()
                spool = self.add(rfid="AA", left=40, seen={"printer": 40})
                finish(spool)
                spool_sync.from_printer(self.library, {"0-0": {"loaded": False}})
                self.report(900)
                self.assertEqual((spool["state"], spool["left"]), ("open", 900))

    def run_out(self, spool):
        spool_sync.ran_out(self.library, [spool["id"]])

    def test_a_zero_before_it_has_been_read_does_not_stay(self):
        spool = self.add(rfid="AA", left=40, seen={"printer": 40})
        for reported in (0, 40):
            self.report(reported)
        self.assertEqual(spool["left"], 40)

    def test_a_wobbling_estimate_leaves_a_weighed_spool_alone(self):
        spool = self.add(rfid="AA", left=640, weighed="2026-01-01", seen={"printer": 700})
        for reported, left in ((690, 630), (700, 630), (690, 630), (700, 630), (670, 610)):
            spool_sync.from_printer(self.library, {"0-0": tray(rfid="AA", left=reported)})
            self.assertEqual((spool["left"], spool["weighed"]), (left, "2026-01-01"))

    def test_a_brief_zero_is_ignored(self):
        spool = self.add(rfid="AA", left=640)
        spool_sync.from_printer(self.library, {"0-0": tray(rfid="AA", left=0)})
        self.assertEqual(spool["left"], 640)

    def test_a_picked_spool_leaves_the_slot_with_the_filament(self):
        spool = self.add()
        self.library.assign_slot("0-1", spool["id"], tray())
        spool_sync.from_printer(self.library, {"0-1": tray()})
        self.assertIn("0-1", self.library.data["slots"])
        spool_sync.from_printer(self.library, {"0-1": tray(line="PETG Basic")})
        self.assertNotIn("0-1", self.library.data["slots"])

    def test_a_deleted_spool_stays_deleted_until_it_is_restored(self):
        spool = self.add(rfid="AA")
        trays = {"0-0": tray(rfid="AA", left=500)}
        self.library.delete({"id": spool["id"]})
        spool_sync.from_printer(self.library, trays)
        self.assertEqual(self.library.spools, [])
        spool_sync.restore_deleted(self.library, "0-0", trays)
        self.assertEqual(len(self.library.spools), 1)

    def test_bambus_values_do_not_undo_changes_made_here(self):
        spool_sync.from_cloud(self.library, [entry()])
        spool = self.library.spools[0]
        self.assertEqual((spool["line"], spool["state"]), ("PLA Basic", "sealed"))
        self.library.edit({"id": spool["id"], "line": "My PLA"})
        spool_sync.from_cloud(self.library, [entry(netWeight=800)])
        spool = self.library.spools[0]
        self.assertEqual((spool["line"], spool["left"]), ("My PLA", 800))

    def test_two_entries_for_one_spool_are_merged(self):
        self.add(cloud_id=1, note="From the shop")
        self.add(rfid="AA", left=700, seen={"printer": 700})
        spool_sync.from_cloud(self.library, [entry(RFID="AA", netWeight=700)])
        self.assertEqual(len(self.library.spools), 1)
        spool = self.library.spools[0]
        self.assertEqual((spool["rfid"], spool["left"], spool["note"]), ("AA", 700, "From the shop"))

    def test_spools_removed_in_bambu_stay_here(self):
        spool_sync.from_cloud(self.library, [entry()])
        spool_sync.from_cloud(self.library, [])
        self.assertFalse(self.library.spools[0]["in_bambu"])
