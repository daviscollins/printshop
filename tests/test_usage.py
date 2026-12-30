import unittest

import support  # noqa: F401  (makes printshop importable)
from printshop import usage

RED = {"line": "PLA Basic", "color": "Red", "hex": ["#FF0000"]}
GREEN = {"line": "PETG Basic", "color": "Green", "hex": ["#00FF00"]}


def task(start, grams, ok=True, **fields):
    return {"name": f"at {start}", "start": start, "end": start + 100, "ok": ok, "grams": grams, "split": []} | fields


def entry(started, **fields):
    base = {"id": f"p{started}", "name": f"at {started}", "job": "0", "started": started, "ended": started + 100}
    return base | {"result": "finished"} | fields


def spool(spool_id, about, price=None):
    return {"id": spool_id, "price": price, "total": 1000} | about


def build(history=(), log=(), by_hand=(), spools=(), files=None, kg_price=None):
    return usage.build(dict(history), list(log), list(by_hand), list(spools), files or {}, kg_price)


def shown(found):
    return [(line["color"], line["spool"], line["grams"]) for line in found["lines"]]


class UsageTest(unittest.TestCase):
    rolls = {"r": RED, "g": GREEN}

    def test_a_print_known_twice_counts_once(self):
        by_job = entry(100_000, job="7", fed=["r"], rolls=self.rolls)
        by_time = entry(200_000, fed=["g"], rolls=self.rolls)
        history = {"7": task(150_000, 40), "8": task(200_300, 20)}
        found = build(history, [by_job, by_time])
        self.assertEqual(shown(found), [("Red", "r", 40), ("Green", "g", 20)])
        self.assertEqual(found["since"], 150_000)

    def test_two_printers_at_once_keep_their_own_prints(self):
        log = [entry(1000, id="a", fed=["r"], rolls=self.rolls), entry(1060, id="b", printer="b2", fed=["g"], rolls=self.rolls)]
        history = {"7": task(1055, 40, serial="S1"), "8": task(1005, 20, serial="S2")}
        found = usage.build(history, log, [], [], {}, serials={"first": "S1", "b2": "S2"})
        self.assertEqual(sorted(shown(found)), [("Green", "g", 20), ("Red", "r", 40)])

    def test_the_accounts_split_is_matched_to_the_spools_that_fed_it(self):
        split = [
            {"grams": 30, "type": "PLA", "hex": ["#FF0000"], "filament": ""},
            {"grams": 10, "type": "PETG", "hex": ["#00FF00"], "filament": ""},
            {"grams": 5, "type": "ABS", "hex": ["#123456"], "filament": ""},
        ]
        log = [entry(1000, job="7", fed=["r", "g"], rolls=self.rolls)]
        found = build({"7": task(1000, 45, split=split)}, log)
        self.assertEqual(shown(found), [("Red", "r", 30), ("Green", "g", 10), ("", None, 5)])
        self.assertEqual(found["lines"][2]["line"], "ABS")

    def test_without_a_split_the_measured_drop_says_how_its_divided(self):
        measured = {"used": {"r": 20}, "fed": ["r", "g"], "rolls": self.rolls}
        cases = [
            (25, measured, [("Red", "r", 20), ("Green", "g", 5)]),  # the rest is the other one's
            (10, measured, [("Red", "r", 10)]),  # the estimate moves in big steps
            (25, {"used": {"r": 20}, "fed": ["r"], "rolls": self.rolls}, [("Red", "r", 25)]),
            (25, {"fed": ["r", "g"], "rolls": self.rolls}, [("", None, 25)]),  # could be either
            (25, {}, [("", None, 25)]),
            (0, {"used": {"r": 20}, "rolls": self.rolls}, [("Red", "r", 20)]),
        ]
        for grams, noted, lines in cases:
            with self.subTest(grams=grams, noted=noted):
                self.assertEqual(shown(build({"7": task(1000, grams)}, [entry(1000, job="7", **noted)])), lines)

    def test_totals_are_what_the_sources_say(self):
        history = {str(n): task(n * 10_000, 7.3) for n in range(1, 51)}
        noted = {"used": {"r": 10}, "fed": ["r", "g"], "rolls": self.rolls}
        log = [entry(n * 10_000, job=str(n), **noted) for n in range(1, 51, 2)]
        found = build(history, log, [{"spool": "r", "grams": 12, "at": 5} | RED])
        total = sum(line["grams"] for line in found["lines"])
        self.assertAlmostEqual(total, 50 * 7.3 + 12, delta=total * 0.01)

    def test_a_deleted_spool_still_counts_as_what_it_was(self):
        log = [entry(1000, used={"r": 20}, rolls=self.rolls)]
        by_hand = [{"spool": "g", "grams": 5, "at": 2000} | GREEN]
        self.assertEqual(shown(build(log=log, by_hand=by_hand)), [("Red", "r", 20), ("Green", "g", 5)])

    def test_a_spool_noted_before_materials_were_is_looked_up(self):
        self.assertEqual(shown(build(log=[entry(1000, used={"r": 20})], spools=[spool("r", RED)])), [("Red", "r", 20)])

    def test_costs(self):
        log = [entry(1000, used={"r": 100, "g": 50}, rolls=self.rolls)]
        spools = [spool("r", RED, price=20), spool("g", GREEN)]
        self.assertEqual([line["cost"] for line in build(log=log, spools=spools)["lines"]], [2, None])
        self.assertEqual([line["cost"] for line in build(log=log, spools=spools, kg_price=10)["lines"]], [2, 0.5])

    def test_running_and_unknown_prints_are_left_out(self):
        log = [entry(1000, ended=None, result="", used={"r": 9}), entry(2000, result="unknown", used={"r": 9})]
        self.assertEqual(build(log=log), {"since": None, "lines": [], "wins": []})

    def test_guests_dont_get_the_project_of_what_they_cant_open(self):
        line = {"name": "a", "file": "Gifts/Mia/a.stl", "project": "Gifts/Mia"}
        guest = usage.for_guests({"lines": [line, line | {"file": "Gifts/b.stl", "project": "Gifts"}], "wins": []}, {"Gifts/b.stl"})
        self.assertEqual([line["project"] for line in guest["lines"]], ["", "Gifts"])

    def test_guests_get_no_costs_and_no_names_they_cant_open(self):
        log = [entry(1000, used={"r": 20}, wins=["r"]), entry(200_000, used={"r": 5})]
        found = build(log=log, spools=[spool("r", RED, 20)], files={"p1000": "Hidden/a.stl", "p200000": "Roller/b.stl"})
        guest = usage.for_guests(found, {"Roller/b.stl"})
        seen = [(line["grams"], line["name"], line["file"]) for line in guest["lines"]]
        self.assertEqual(seen, [(20, "", ""), (5, "at 200000", "Roller/b.stl")])
        self.assertFalse(any("cost" in line for line in guest["lines"]))
        self.assertEqual((guest["wins"][0]["name"], guest["wins"][0]["file"]), ("", ""))
