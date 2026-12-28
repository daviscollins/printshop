import json
import threading
import time
from unittest import mock

import support
from printshop import models
from printshop.maintenance import DAY, HOUR, Maintenance, correct_model, health_codes, live_readings, parse_task
from printshop.print_log import PrintLog
from printshop.printer import merge_report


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

    def test_a_printer_saved_as_another_model_keeps_its_hours_until_and_after_the_switch(self):
        at = {"name": "a", "start": self.now - 2 * HOUR, "end": self.now - HOUR, "ok": True, "grams": 0, "mm": 0}
        self.care.history = {"1": at | {"serial": "32X00A000000000"}}
        for model in ("P2S", "H3C"):
            self.assertEqual(len(self.care.all_prints([], "32X00A000000000", model)), 1, model)

    def test_prints_logged_under_the_wrong_model_move_with_the_switch(self):
        log = PrintLog(self.folder, threading.RLock(), lambda: None)
        log.prints = [{"id": "a"}, {"id": "b", "model": "P2S"}, {"id": "c", "model": "A1"}]
        correct_model(self.care, log, "H3C", "P2S")
        self.assertEqual([p["model"] for p in log.prints], ["H3C", "H3C", "A1"])
        self.assertEqual(PrintLog(self.folder, threading.RLock(), None).prints, log.prints)

    def test_a_real_printer_of_the_old_model_keeps_its_own_prints(self):
        log = PrintLog(self.folder, threading.RLock(), lambda: None)
        log.prints = [{"id": "a", "model": "P2S"}]
        self.care.history = {"1": {"serial": "22E8AJ000000000"}, "2": {"serial": "32X00A000000000"}}
        correct_model(self.care, log, "H3C", "P2S")
        self.assertEqual(log.prints, [{"id": "a", "model": "P2S"}])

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
        self.assertEqual(health_codes({"hms": [warning, "odd"]}), [models.GREASE_Z])
        self.assertTrue(self.view(codes=[models.GREASE_Z])[1]["z"]["says"])
        self.care.mark({"task": "z"}, self.model)
        self.assertNotIn("says", self.view(codes=[models.GREASE_Z])[1]["z"])

    def test_every_printer_with_z_screws_listens_for_grease(self):
        for name, model in models.MODELS.items():
            for task in model.tasks:
                self.assertEqual(models.GREASE_Z in task.get("codes", ()), task["id"] == "z", name)

    def with_jobs(self, *jobs):
        """Gives this test's printer other jobs."""
        jobs = [{"name": "", "how": ""} | job for job in jobs]
        other = {"P2S": models.MODELS["P2S"]._replace(tasks=jobs)}
        patch = mock.patch.dict(models.MODELS, other)
        patch.start()
        self.addCleanup(patch.stop)

    def test_a_job_can_come_due_after_hours_of_printing(self):
        self.with_jobs({"id": "filter", "must": True, "hours": 1440})
        long_ago = self.now - 1500 * HOUR

        def after(hours):
            log = [{"name": "Long", "job": "1", "started": long_ago, "ended": long_ago + hours * HOUR}]
            return self.view([log[0] | {"result": "finished"}])[1]["filter"]

        self.assertEqual((after(1439)["left"], after(1439.5)["left"], after(1440)["left"]), (1, 1, 0))
        self.assertEqual((after(1439)["unit"], after(1439)["count"]), ("hours", 1439))
        self.assertEqual(after(1439)["every"], "1440 hours of printing")
        self.care.mark({"task": "filter"}, self.model)
        self.assertEqual(after(1440)["left"], 1440)

    def test_a_job_can_wait_until_the_printer_asks(self):
        self.with_jobs({"id": "belts", "must": True, "codes": ("A", "B")})
        waiting = self.view(codes=["C"])[1]["belts"]
        self.assertEqual((waiting["left"], waiting["unit"], waiting.get("says")), (None, "asked", None))
        for code in ("A", "B"):
            asked = self.view(codes=[code])[1]["belts"]
            self.assertEqual((asked["left"], asked["says"]), (0, True))
        self.care.mark({"task": "belts"}, self.model)
        done = self.view(codes=["A"])[1]["belts"]
        self.assertEqual((done["left"], done.get("says")), (None, None))

    def test_a_job_for_something_the_printer_may_lack(self):
        self.with_jobs({"id": "dryer", "days": 90, "needs": "dryer"})
        self.assertEqual(self.view()[1], {})
        view = self.care.view([], "", [], [], self.model, has=("dryer",))
        self.assertEqual([task["id"] for task in view["tasks"]], ["dryer"])

    def test_a_seventh_warning_still_counts(self):
        others = [{"attr": 0x03000100, "code": n} for n in range(6)]
        codes = health_codes({"hms": [*others, {"attr": 0x05010400, "code": 0x00030002}]})
        view, tasks = self.view(codes=codes)
        self.assertTrue(tasks["z"]["says"])
        self.assertEqual(len(view["codes"]), 6)  # the page is told of six, as before

    def test_the_nozzle_reading_is_always_the_mounted_tools(self):
        state = {}
        for change in range(20):
            before, after = change % 9 + 1, (change + 1) % 9 + 1
            for step, report in enumerate(support.tool_change("H3C", before, after)):
                merge_report(state, json.loads(json.dumps(report)))
                # the report's own `nozzle_temper` is a parked tool's all along
                self.assertEqual(live_readings(state, "H3C").get("nozzle"), None if step == 2 else 220)

    def test_live_readings_leave_out_what_is_unknown(self):
        state = {"nozzle_temper": 219.6, "bed_temper": "n/a", "wifi_signal": "-48dBm"}
        self.assertEqual(live_readings(state, "P2S"), {"nozzle": 220, "wifi": -48})


class RackUpkeepTest(support.TestInFolder):
    """The jobs of the H3C and P3C."""

    def setUp(self):
        super().setUp()
        self.care = Maintenance(self.folder)

    view = MaintenanceTest.view

    def ids(self, model, **more):
        self.model = model
        return [task["id"] for task in self.care.view([], "", [], [], model, **more)["tasks"]]

    def test_every_warning_makes_its_job_due_until_it_is_done(self):
        for model in ("H3C", "P3C"):
            self.model = model
            self.care.use(model)
            for job in models.MODELS[model].tasks:
                for code in job.get("codes", ()):
                    with self.subTest(model, code=code):
                        others = [f"0000-0000-0000-000{n}" for n in range(8)]
                        task = self.view(codes=[*others, code])[1][job["id"]]
                        self.assertEqual((task["left"], task["says"]), (0, True))
            self.care.mark({"task": "axes"}, model)
            self.assertNotIn("says", self.view(codes=["0501-0400-0003-0004"])[1]["axes"])

    def test_axes_and_belts_wait_for_the_printer(self):
        for model in ("H3C", "P3C"):
            self.model = model
            _, tasks = self.view()
            self.assertEqual([tasks[job]["left"] for job in ("axes", "z", "belts")], [None] * 3)
            self.assertEqual(tasks["filter"]["every"], "1440 hours of printing")

    def test_a_p3cs_dryer_is_optional_and_remembered(self):
        self.assertIn("dryer", self.ids("H3C"))
        self.assertIn("inlets", self.ids("H3C"))
        self.assertNotIn("dryer", self.ids("P3C"))
        self.assertIn("dryer", self.ids("P3C", has=("dryer",)))
        self.care.remember_dryer(True)
        self.assertTrue(Maintenance(self.folder).has_dryer())
        self.care.use("H3C")
        self.assertFalse(self.care.has_dryer())  # that was about the printer before

    def test_neither_grease_stands_in_for_the_other(self):
        self.model = "H3C"
        parts = [
            {"kind": "care", "state": "here", "qty": 1, "name": name}
            for name in ("Lubricant grease", "Grease for Toolhead", "Lubricant oil", "FEP tube")
        ]
        _, tasks = self.view(parts=parts)
        found = {job: tasks[job]["have"] for job in ("z", "lock", "axes", "inlets", "tubes")}
        self.assertEqual((found["z"], found["inlets"]), (["Lubricant grease"], ["Lubricant grease"]))
        self.assertEqual((found["lock"], found["axes"]), (["Grease for Toolhead"], ["Lubricant oil"]))
        self.assertEqual(found["tubes"], ["FEP tube"])
        self.model = "P2S"
        self.assertEqual(self.view(parts=parts)[1]["z"]["have"], ["Lubricant grease"])

    def test_printshop_says_which_intervals_are_its_own(self):
        for model in ("H3C", "P3C"):
            for job in models.MODELS[model].tasks:
                ours = "printshop's suggestion" in job["how"]
                self.assertEqual(ours, "days" in job or "prints" in job, (model, job["id"]))
