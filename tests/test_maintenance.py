import threading
import time

import support
from printshop.maintenance import DAY, GREASE_Z, HOUR, Maintenance, health_codes, live_readings, parse_task
from printshop.print_log import PrintLog


def iso(when):
    return time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(when))


class MaintenanceTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.care = Maintenance(self.folder)
        self.model = "P2S"
        self.now = time.time()

    def history(self, count, hours):
        """One print a day, newest first, the way Bambu's account lists them."""
        starts = [self.now - (day + 1) * DAY for day in range(count)]
        return [
            {"id": count - day, "title": f"Print {day}", "status": 2, "weight": 20}
            | {"startTime": iso(start), "endTime": iso(start + hours * HOUR)}
            for day, start in enumerate(starts)
        ]

    def fetch(self, tasks):
        pages = []

        def call(path):
            pages.append(path)
            after = int(path.partition("&after=")[2] or 10**6)
            return {"hits": [t for t in tasks if t["id"] < after][:50]}

        self.care.fetch_history(call)
        return len(pages)

    def view(self, log=(), codes=(), parts=()):
        view = self.care.view(list(log), "", list(codes), list(parts), self.model)
        return view, {task["id"]: task for task in view["tasks"]}

    def test_what_a_print_used_of_each_filament(self):
        task = self.history(1, hours=1)[0] | {"weight": 50, "costTime": 7200}
        parts = [
            {"weight": 30, "filamentType": "PLA", "sourceColor": "FF0000FF", "filamentId": "GFA00"},
            {"weight": 20, "filamentType": "PETG", "sourceColor": "00FF00FF"},
        ]
        split = parse_task(task | {"amsDetailMapping": parts})["split"]
        found = [(part["grams"], part["type"], part["hex"]) for part in split]
        self.assertEqual(found, [(30, "PLA", ["#FF0000"]), (20, "PETG", ["#00FF00"])])
        for odd in (None, "odd", [None, {"weight": "x"}], parts[:1]):  # missing, nonsense, or not adding up
            with self.subTest(odd):
                self.assertEqual(parse_task(task | {"amsDetailMapping": odd})["split"], [])
        stopped = parse_task(task | {"status": 3, "amsDetailMapping": parts})  # half of its two hours
        self.assertEqual((stopped["grams"], [p["grams"] for p in stopped["split"]]), (25, [15, 10]))

    def test_history_is_only_read_as_far_as_it_is_new(self):
        tasks = self.history(120, hours=1)
        self.assertEqual(self.fetch(tasks), 4)  # 50, 50, 20 and an empty page
        self.assertEqual(self.fetch(tasks), 1)
        self.assertEqual(self.view()[0]["prints"], 120)

    def test_the_axes_need_care_sooner_with_more_printing(self):
        self.assertIn("3 months", self.view()[1]["xy"]["every"])
        self.fetch(self.history(20, hours=6))
        self.assertTrue(self.view()[1]["xy"]["every"].startswith("month "))

    def test_prints_the_account_does_not_know_are_added(self):
        log = [
            {"name": "Local", "job": "1", "started": self.now - 5 * HOUR, "ended": self.now - 3 * HOUR}
            | {"result": "finished", "used": {"a": 40}}
        ]
        view, tasks = self.view(log)
        self.assertEqual((view["hours"], view["prints"], view["kg"]), (2, 1, 0.04))

    def test_upkeep_stays_with_its_printer(self):
        self.care.mark({"task": "plate"}, "P2S")
        done = self.view()[1]["plate"]["last"]
        self.care.use("P1S")
        self.assertEqual(self.care.data["done"], {})
        self.care.use("P2S")
        self.assertEqual(self.view()[1]["plate"]["last"], done)
        self.assertEqual(Maintenance(self.folder).data["model"], "P2S")

    def test_the_same_model_writes_nothing(self):
        for model in ("", "P2S"):
            self.care.use(model)
        self.assertFalse(self.care.file.exists())

    def test_only_the_models_own_jobs_can_be_marked(self):
        for model in ("P1S", ""):  # "xy" oils rods, and is only the P2S's
            with self.subTest(model), self.assertRaises(ValueError):
                self.care.mark({"task": "xy"}, model)

    def test_another_models_prints_are_not_this_printers_hours(self):
        at = {"name": "a", "start": self.now - 2 * HOUR, "end": self.now - HOUR, "ok": True, "grams": 0, "mm": 0}
        self.care.history = {"1": at | {"serial": "22E8AJ000000000"}, "2": at | {"serial": "01P00A000000000"}}
        logged = [{"name": "b", "started": self.now - 9 * HOUR, "ended": self.now - 8 * HOUR, "result": "finished", "model": "P1S"}]
        self.assertEqual(len(self.care.all_prints(logged, "", "P2S")), 1)
        self.assertEqual(len(self.care.all_prints(logged, "", "P1S")), 2)

    def test_nothing_on_a_p1s_oils_the_carbon_rods(self):
        self.model = "P1S"
        tasks = self.view()[1]
        self.assertNotIn("xy", tasks)
        self.assertIn("Never put grease or oil", tasks["x"]["how"])
        self.assertEqual(tasks["x"]["have"], [])
        self.assertEqual(
            {i: t["every"] for i, t in tasks.items() if t["must"]},
            {"x": "month", "yz": "month", "rust": "3 months", "z": "3 months", "fans": "week"},
        )

    def units(self, *names):
        return [{"kind": "gear", "name": name, "state": "here", "qty": 1, "on": True} for name in names]

    def test_an_a1_has_its_own_jobs_and_no_rods(self):
        self.model = "A1"
        tasks = self.view(parts=self.units("AMS lite"))[1]
        self.assertEqual(list(tasks), ["x", "y", "z", "idlers", "heater", "fans", "plate", "tip", "litetubes", "belts", "lite"])
        self.assertEqual(
            {i: t["every"] for i, t in tasks.items() if t["must"]},
            {"x": "month", "y": "month", "z": "3 months", "idlers": "3 months", "heater": "month", "fans": "week",
             "litetubes": "2 months"},
        )
        self.assertFalse([t for t in tasks.values() if " rods" in t["name"] or "chamber" in t["how"]])
        for task in ("plate", "tip", "belts", "lite"):
            self.assertIn("printshop's suggestion", tasks[task]["how"], task)

    def test_a_mini_has_one_screw_and_a_z_rail(self):
        self.model = "A1 mini"
        tasks = self.view(parts=self.units("AMS lite"))[1]
        self.assertEqual(
            list(tasks),
            ["x", "zrail", "y", "z", "idlers", "heater", "fans", "plate", "tip", "litetubes", "belts", "lite"],
        )
        self.assertEqual(tasks["z"]["name"], "Grease the lead screw")
        self.assertNotIn("580", tasks["litetubes"]["how"])

    def test_an_x2d_looks_after_both_extruders(self):
        self.model = "X2D"
        tasks = self.view(parts=self.units("AMS 2 Pro"))[1]
        self.assertEqual(
            list(tasks),
            ["xy", "z", "camera", "nozzles", "dust", "extruder", "auxiliary", "plate", "tip", "filter", "tubes", "dry"],
        )
        self.assertEqual([i for i, t in tasks.items() if t["must"]], ["xy", "z", "camera"])
        for task in set(tasks) - {"xy", "z", "camera"}:
            self.assertIn("printshop's suggestion", tasks[task]["how"], task)

    def test_desiccant_is_for_the_boxed_units(self):
        self.model = "A1"
        self.assertIn("dry", self.view(parts=self.units("AMS 2 Pro"))[1])
        for task in ("lite", "litetubes"):
            self.assertNotIn(task, self.view(parts=self.units("AMS 2 Pro"))[1])
        self.assertIn("dry", self.view()[1])  # none listed, so nothing is ruled out

    def test_a_p2s_keeps_its_jobs(self):
        everything = ["xy", "z", "plate", "tip", "dust", "tubes", "dry"]
        for parts in ([], self.units("AMS 2 Pro"), self.units("My upstairs AMS")):
            self.assertEqual(list(self.view(parts=parts)[1]), everything)

    def test_an_a1s_prints_are_its_own(self):
        at = {"name": "a", "start": self.now - 2 * HOUR, "end": self.now - HOUR, "ok": True, "grams": 0, "mm": 0}
        self.care.history = {"1": at | {"serial": "03900A000000000"}}
        self.assertEqual(len(self.care.all_prints([], "", "A1")), 1)
        self.assertEqual(self.care.all_prints([], "", "P2S"), [])
        self.care.mark({"task": "plate"}, "P2S")
        self.care.use("A1")
        self.care.use("P2S")
        self.assertIn("plate", self.care.data["done"])

    def test_no_printer_picked_means_no_printers_jobs(self):
        self.model = ""
        self.assertEqual(self.view()[0]["tasks"], [])

    def test_a_print_is_logged_with_its_model(self):
        log = PrintLog(self.folder, threading.RLock(), lambda: None)
        log.track({"subtask_name": "ears", "gcode_state": "RUNNING", "subtask_id": "1", "model": "P2S"}, {})
        self.assertEqual(log.prints[0]["model"], "P2S")

    def test_marking_and_taking_it_back(self):
        self.care.mark({"task": "plate", "date": "2026-01-05"}, self.model)
        first = self.view()[1]["plate"]["last"]
        self.care.mark({"task": "plate"}, self.model)
        self.assertGreater(self.view()[1]["plate"]["last"], first)
        self.care.mark({"task": "plate", "undo": True}, self.model)
        self.assertEqual(self.view()[1]["plate"]["last"], first)
        for body in ({"task": "unknown"}, {"task": "z", "date": "soon"}, {"task": "z", "date": "2099-01-01"}):
            with self.assertRaises(ValueError):
                self.care.mark(body, self.model)

    def test_the_printer_can_ask_for_grease(self):
        warning = {"attr": 0x05010400, "code": 0x00030002}
        self.assertEqual(health_codes({"hms": [warning, "odd"]}), [GREASE_Z])
        self.assertTrue(self.view(codes=[GREASE_Z])[1]["z"]["says"])
        self.care.mark({"task": "z"}, self.model)
        self.assertNotIn("says", self.view(codes=[GREASE_Z])[1]["z"])

    def test_live_readings_leave_out_what_is_unknown(self):
        state = {"nozzle_temper": 219.6, "bed_temper": "n/a", "wifi_signal": "-48dBm"}
        self.assertEqual(live_readings(state, "P2S"), {"nozzle": 220, "wifi": -48})
