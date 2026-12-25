import time

import support
from printshop.maintenance import DAY, GREASE_Z, HOUR, Maintenance, health_codes, live_readings


def iso(when):
    return time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(when))


class MaintenanceTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.care = Maintenance(self.folder)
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
        view = self.care.view(list(log), "", list(codes), list(parts))
        return view, {task["id"]: task for task in view["tasks"]}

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

    def test_marking_and_taking_it_back(self):
        self.care.mark({"task": "plate", "date": "2026-01-05"})
        first = self.view()[1]["plate"]["last"]
        self.care.mark({"task": "plate"})
        self.assertGreater(self.view()[1]["plate"]["last"], first)
        self.care.mark({"task": "plate", "undo": True})
        self.assertEqual(self.view()[1]["plate"]["last"], first)
        for body in ({"task": "unknown"}, {"task": "z", "date": "soon"}, {"task": "z", "date": "2099-01-01"}):
            with self.assertRaises(ValueError):
                self.care.mark(body)

    def test_the_printer_can_ask_for_grease(self):
        warning = {"attr": 0x05010400, "code": 0x00030002}
        self.assertEqual(health_codes({"hms": [warning, "odd"]}), [GREASE_Z])
        self.assertTrue(self.view(codes=[GREASE_Z])[1]["z"]["says"])
        self.care.mark({"task": "z"})
        self.assertNotIn("says", self.view(codes=[GREASE_Z])[1]["z"])

    def test_live_readings_leave_out_what_is_unknown(self):
        state = {"nozzle_temper": 219.6, "bed_temper": "n/a", "wifi_signal": "-48dBm"}
        self.assertEqual(live_readings(state), {"nozzle": 220, "wifi": -48})
