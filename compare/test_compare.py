#!/usr/bin/env python3
"""Checks the comparison itself: today's server is the same as itself, and a copy with one thing changed is found out."""

import json
import re
import sys
import tempfile
import unittest
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from container import ROOT, go_inside

go_inside(server=False)

import run  # noqa: E402
from same import Comparison  # noqa: E402
from servers import prepare_app  # noqa: E402

EVERYTHING = {
    "files": ["*"],
    "talks to": ["printer", "bambu", "github", "helper"],
    "visitors": ["owner", "owner away", "guest", "stranger"],
}
HISTORY_THEN_IDEAS = """\
            self.sync_extra("history", self.care.fetch_history, token)
            self.reading = self.asked.is_set()  # the ideas can take a while
            self.sync_extra("ideas", self.ideas.sync, token)"""
# What's changed on purpose: (the file, what's in it, what it becomes, the case that notices, where it does)
CHANGES = {
    "a number": ("settings.py", "EDGE = 30", "EDGE = 31", "data: a new installation", r"/api/state: body\.settings\.edge_g$"),
    "wording": ("settings.py", "The price needs to be", "The price has to be", "settings: read and changed", r"step 4.*body\.error$"),
    "a spool's weight": ("library.py", 'spool["left"] - grams, 1', 'spool["left"] - grams, 0', "spools: used, finished and opened again", r"body\.spools\[\d+\]\.left$"),
    "a header": ("web.py", '"X-Frame-Options", "DENY"', '"X-Frame-Options", "SAMEORIGIN"', "visitors: refusals", r"headers\.x-frame-options"),
    "a status": ("web.py", 'super().__init__(404, "Not found")', 'super().__init__(410, "Not found")', "visitors: the page and its files", r"status$"),
    "who may see a file": ("auth.py", "write_over(self.file, data, 0o600", "write_over(self.file, data, 0o644", "visitors: a guest is invited and leaves", r"files: data/auth\.json\.mode$"),
    "what's saved": ("settings.py", 'settings["edge_g"] = edge', 'settings["edge_g"] = edge + 1', "settings: read and changed", r"files: data/settings\.json\.contents\.edge_g$"),
    "the order of requests": (
        "bambu.py",
        HISTORY_THEN_IDEAS,
        "\n".join(reversed(HISTORY_THEN_IDEAS.split("\n"))),
        "bambu: spools of the account",
        r"what bambu was asked",
    ),
    "what a printer is sent": ("mqtt.py", '"sequence_id": "0"', '"sequence_id": "1"', "printer: connected in setup", r"what the printer at .* was asked"),
}


def compare(changed=None, wanted=()):
    """Today's server beside itself, or beside a copy with a change."""
    apps = [Path(tempfile.mkdtemp()) for _ in range(2)]
    for app in apps:
        prepare_app(app)
    if changed:
        name, old, new = changed
        file = apps[1] / "printshop" / name
        text = file.read_text()
        if old not in text:
            raise ValueError(f"{name} has no {old!r} any more")
        file.write_text(text.replace(old, new))
    today, other = ((["python", "-B", str(app / "server.py")], app) for app in apps)
    return run.run_all(run.load_cases(wanted), today, other, EVERYTHING)


class ComparisonTest(unittest.TestCase):
    def test_the_same_server_has_no_differences(self):
        results = compare()
        self.assertGreater(len(results), 20)
        for result in results:
            self.assertEqual(([], []), (result.differences, result.missing), f"{result.name}, as {result.role}: {result.differences}")

    def test_a_change_is_found_and_named(self):
        with ThreadPoolExecutor(4) as pool:
            looked = {what: pool.submit(compare, change[:3], [change[3]]) for what, change in CHANGES.items()}
        for what, (*_, place) in CHANGES.items():
            with self.subTest(what):
                found = [where for result in looked[what].result() for where, _, _ in result.differences]
                self.assertTrue(any(re.search(place, where) for where in found), found)

    def test_what_counts_as_the_same(self):
        now = 1_800_000_000

        def differs(today, new, **options):
            return bool(Comparison({"c0ffee00"}, now).differences(today, new, **options))

        self.assertFalse(differs({"id": "0a1b2c3d", "of": "0a1b2c3d"}, {"id": "9f8e7d6c", "of": "9f8e7d6c"}))
        self.assertTrue(differs({"id": "0a1b2c3d", "of": "0a1b2c3d"}, {"id": "9f8e7d6c", "of": "11111111"}))
        self.assertTrue(differs({"a": "0a1b2c3d", "b": "1a1b2c3d"}, {"a": "9f8e7d6c", "b": "9f8e7d6c"}))
        self.assertTrue(differs({"id": "c0ffee00"}, {"id": "9f8e7d6c"}))  # it was there before
        rev = "{}-1798617130787-55ff11e1".format
        self.assertFalse(differs({"rev": rev(5)}, {"rev": rev(6)}))
        self.assertTrue(differs({"rev": rev("g5")}, {"rev": rev(5)}))
        self.assertTrue(differs({"hex": ["ff0000"]}, {"hex": ["00ff00"]}))
        self.assertFalse(differs({"at": now}, {"at": now + 1.5}))
        self.assertTrue(differs({"at": now}, {"at": now + 3}))
        self.assertFalse(differs({"left": 5}, {"left": 5.0}))
        self.assertTrue(differs({"left": 5}, {"left": 5.1}))
        self.assertTrue(differs({"on": True}, {"on": 1}))
        self.assertTrue(differs({"a": None}, {}))
        self.assertFalse(differs({"a": 1, "b": 2}, {"b": 2, "a": 1}))
        self.assertTrue(differs({"file": {"a": 1, "b": 2}}, {"file": {"b": 2, "a": 1}}, ordered=True))

    def test_accepted_differences(self):
        result = run.Result({"name": "a case"}, "owner")
        result.differences = [("step 1: body.error", "Expecting value", "Bad request"), ("step 2: body.error", "One", "Two")]
        entries = [
            {"case": "a case", "place": "step 1: body.error", "new": "Bad request"},
            {"case": "a case", "place": "step 2: body.error", "today": "Something else"},
        ]
        self.assertEqual([count for _, count in run.set_aside([result], entries)], [1, 0])
        self.assertEqual(result.differences, [("step 2: body.error", "One", "Two")])

    def test_todays_tests_are_all_listed(self):
        listed = json.loads((ROOT / "compare/tests.json").read_text())
        names = {case["name"] for case in run.load_cases()}
        self.assertEqual(run.check_tests(listed, set(), names)[1], [])
        gone = dict(listed)
        gone.pop(next(iter(gone)))
        self.assertIn("is new", run.check_tests(gone, set(), names)[1][0])


if __name__ == "__main__":
    unittest.main(argv=[sys.argv[0], *sys.argv[1:]])
