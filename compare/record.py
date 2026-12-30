#!/usr/bin/env python3
"""
Runs today's tests, notes what goes into and comes out of the functions in WATCHED, and writes that to
server/rules/tests/recorded/, for the Rust rules to be tested with. Needs only Docker.

What was recorded before stays as it is when only times and ids differ, so a change in these files is a change in what
the server does.
"""

import base64
import contextlib
import datetime
import io
import json
import os
import re
import sys
import threading
import time
import types
import unittest
import zipfile
from pathlib import Path

from container import ROOT, go_inside

RECORDED = ROOT / "server/rules/tests/recorded"
TESTS = ROOT / "compare/tests.json"
MADE_FROM = ROOT / "compare/recorded-from.txt"  # the commit of today's server, for behind.sh
TESTED = str(ROOT / "tests")
LARGEST = 300_000  # characters in one recording
AMS_LITE = "AMS lite"

# {kind: {module: its functions, or a class and its methods}}. Only what others use of a module: how it's divided inside
# is up to the new server.
WATCHED = {
    "printer": {
        "printer": "feeding slot_bits read_trays view_units parse_tray grams_left model_of unit_model is_occupied "
        "unit_names feeds view_ams view_zone has_dryer view_tools "
        "view_job nozzle view_nozzles",
        "mqtt": "packet_length take_packet",
    },
    "tools": {
        "tools": "merge merge_outside is_changing is_moving mounted temperature mounted_temperature "
        "view fitted serial_of describe fed_from tool_of_outside",
        "tool_items": "signature follow describe",
    },
    "spools": {
        "library": "mark_open unfinish mark_finished kind_of clean_look same_filament slot_key tray_key",
        "library.Library": "edit use finish reopen delete assign_slot set_low owned orders_arrived",
        "spool_sync": "clean_tag find_twin merge_spools take_reading from_printer last_seen_in ran_out restore_deleted "
        "from_cloud describe_entry is_see_through slot_of",
        "state": "view_spool latest_places find_loaded",
    },
    "upkeep": {
        "maintenance": "correct_model live_readings health_codes timestamp within parse_task split_of tasks_in "
        "parse_hours spelled time_done",
        "maintenance.Usage": "totals",
        "maintenance.Maintenance": "use remember_dryer has_dryer reading set_reading claim_reading record_counters has_seen "
        "view all_prints mark",
    },
    "parts": {
        "models": "model_of_serial nozzles_of tools_of bed_of is_offered",
        "in_use": "ams_model put_on take_off trim",
        "accessories": "fits_of bed_of fits_model stamp printer_model grants fill_in",
        "accessories.Accessories": "edit follow_tools swap_printer put_away take_back pick_ams connected use delete arrived "
        "add_starter_kit owned",
    },
    "orders": {
        "orders": "read parse merge combine",
        "order_lines": "normalize line_in quantity_in is_bare_quantity bare_quantity",
        "order_parts": "find_product clean has_price row_quantity find_parts listed_printers",
        "order_text": "from_html is_picture is_email from_email",
        "order_import": "fit_to order_note",
        "order_import.OrderImport": "annotate add",
    },
    "names": {
        "model_names": "nfc simplify words group file_labels",
        "catalog": "hex_color hex_colors find_color",
        "ideas": "find_collection project_name link_to file_name picture_ending",
        "updates": "number is_big published",
        "project_folder": "ending is_video split_path check_name file_notes set_file_note",
    },
    "prints": {
        "print_log": "match_file",
        "print_log.PrintLog": "track last in_print assign change_model give_up rename_project",
        "printers": "maker",
    },
    "usage": {"usage": "build join for_guests"},
    "projects": {
        "project_view": "sort_files web_link choose_front choose_cover find_stock color_distance for_guests",
        "threemf": "read read_objects read_filaments changes in_words",
    },
    "settings": {"settings.Settings": "view edit"},
    "setup": {"setup_wizard.Setup": "which model found view migrate", "printers.PrinterFile": "all get removed"},
    "desk": {"state.Shop": "state guest_state usage", "printer.Printer": "receive follow_rack"},
}

# What a test may use besides what's recorded, since it only looks at the outcome or puts the parts together
ONLY_LOOKING = set(
    "accessories.Accessories.parts accessories.Accessories.find accessories.new_part library.Library.spools "
    "library.Library.find library.Library.find_by library.new_spool common.today in_use.uses in_use.used "
    "print_log.PrintLog.copy printers.Printers.of printers.Printers.refresh printers.Printers.saved "
    "setup_wizard.Setup.saved tool_items.in_rack".split()
)

ID = re.compile(r"(?<![0-9a-zA-Z])(?:[0-9a-f]{32}|[0-9a-f]{8}|[0-9a-f]{6})(?![0-9a-zA-Z])")
WRITTEN_TIME = re.compile(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ")
A_WHILE = 300 * 86400


class CantRecord(Exception):
    pass


# ── the clock ──

real_time, clock = time.time, threading.local()


def now():
    """Stands still while something is being recorded, so there's one time that it all happened at."""
    return getattr(clock, "at", None) or real_time()


class Date(datetime.date):
    @classmethod
    def today(cls):
        return cls.fromtimestamp(time.time())


class DateTime(datetime.datetime):
    @classmethod
    def now(cls, tz=None):
        return cls.fromtimestamp(time.time(), tz)


# ── writing down what goes in and comes out ──


def write_down(value):
    """The value as JSON has it. What the rules can't have either, such as a folder, can't be recorded."""
    if value is None or isinstance(value, (bool, int, str)):
        return value
    if isinstance(value, float):
        if value != value or abs(value) == float("inf"):
            raise CantRecord("a number JSON doesn't have")
        return value
    if isinstance(value, bytes):
        return {"base64": base64.b64encode(value).decode()}
    if isinstance(value, dict):
        return {key if isinstance(key, str) else str(key): write_down(item) for key, item in value.items()}
    if isinstance(value, tuple) and hasattr(value, "_asdict"):
        return write_down(value._asdict())
    if isinstance(value, (set, frozenset)):
        return sorted((write_down(item) for item in value), key=str)
    if isinstance(value, (list, tuple, type({}.keys()), type({}.values()))):
        return [write_down(item) for item in value]
    if isinstance(value, Path):
        if value.is_file():
            return {"file": value.name, "base64": base64.b64encode(value.read_bytes()).decode()}
        raise CantRecord("a folder")
    for kind in type(value).__mro__:
        if kind.__name__ in STATE:
            clock.busy = True  # what's called for this isn't worth recording
            try:
                kept = STATE[kind.__name__](value)
            except AttributeError as error:  # a test that made only some of it
                raise CantRecord(f"only some of a {kind.__name__}") from error
            finally:
                clock.busy = False
            return {key: write_down(item) for key, item in kept.items()}
    raise CantRecord(type(value).__name__)


def models_of(accessories):
    """{printer: its model}, for the ones its things are on, and the one that a call is about."""
    data = accessories.library.data
    printers = {"first", *data.get("by_printer", {}), *(p for part in data.get("parts", []) for p in part.get("printers") or {})}
    printers |= getattr(clock, "asked", set())
    found = {}
    for printer in sorted(printers):
        try:
            found[printer] = accessories.model_of(printer)
        except TypeError:  # a test with only the first printer
            found[printer] = ""
    return found


STATE = {
    "Library": lambda o: {"library": o.data},
    "Accessories": lambda o: {"library": o.library.data, "models": models_of(o), "all": o.models(), "tool_hours": o.tool_hours},
    "OrderImport": lambda o: STATE["Accessories"](o.accessories),
    "Maintenance": lambda o: {"care": o.data, "history": o.history, "counters_saved": o.counters_saved},
    "Usage": lambda o: {"prints": o.prints, "running_since": o.running_since, "now": o.now, "reading": o.reading},
    "PrintLog": lambda o: {"prints": o.prints},
    "Settings": lambda o: {"settings.json": text_of(o.file)},
    "PrinterFile": lambda o: {"printer.json": text_of(o.path)},
    "Setup": lambda o: STATE["PrinterFile"](o.printers) | {"was_in_use": o.was_in_use(), "signed_in": o.account_file.exists()},
    "Printer": lambda o: {"id": o.id, "says": said_by(o)}
    | STATE["Accessories"](o.accessories)
    | STATE["Maintenance"](o.care)
    | STATE["Settings"](o.settings)
    | STATE["PrintLog"](o.projects.prints),
    "Shop": lambda o: STATE["Library"](o.library)
    | STATE["Maintenance"](o.care)
    | STATE["Settings"](o.settings)
    | STATE["PrinterFile"](o.setup.printers)
    | STATE["PrintLog"](o.projects.prints)
    | {"printers": {printer: said_by(follower) for printer, follower in o.printers.followers.items()}, "notes": o.projects.notes, "tree": o.projects.tree, "saves": o.projects.saves.history, "models": o.projects.saves.models},
}


def said_by(follower):
    """What a printer reported so far, and what's known from that."""
    known = ("model", "serial", "ams", "status", "error", "last_report", "state", "appeared")
    return {key: getattr(follower, key) for key in known}


def text_of(file):
    """As text, since it can also be damaged."""
    return file.read_text() if file.exists() else None


REAL_JOBS = []


def made_up_jobs():
    """The jobs that a test gave the P2S in place of its own, or None."""
    jobs = sys.modules["printshop.models"].MODELS["P2S"].tasks
    REAL_JOBS.append(jobs)  # the first time is before any test
    return jobs if jobs is not REAL_JOBS[0] else None


class Recorder:
    def __init__(self):
        self.cases = {kind: [] for kind in WATCHED}
        self.covers = {}  # {test: what was recorded in it}
        self.others = {}  # {test: what else of the server it used itself}
        self.left_out = {}  # {function: why}
        self.reports = []  # [(what was known, [reports])]
        self.sequences = {}  # {id of what's known: where it is in `reports`}
        self.test = None

    def note(self, name):
        if self.test:
            self.note_in(self.test, name)

    def note_in(self, test, name):
        self.covers.setdefault(test, set()).add(name)

    def profile(self, frame, event, _):
        """Called for every call in Python. What a test calls itself and isn't recorded is what the recordings don't cover."""
        if event == "call" and self.test and "/app/printshop/" in frame.f_code.co_filename and frame.f_back:
            if frame.f_back.f_code.co_filename.startswith(TESTED):
                name = f"{Path(frame.f_code.co_filename).stem}.{frame.f_code.co_qualname}"
                self.others.setdefault(self.test, set()).add(name)

    def watch(self, kind, name, function, has_state):
        """The function, with a note made of every call."""

        def noted(*given, **named):
            if threading.current_thread() is not threading.main_thread() or getattr(clock, "busy", False):
                return function(*given, **named)
            is_outer = getattr(clock, "at", None) is None
            if is_outer:
                clock.at = time.time()
            case, before = {"call": name, "now": clock.at}, None
            if is_outer:
                texts = [value for value in (*given, *named.values()) if isinstance(value, str)]
                clock.asked = {text for text in texts if re.fullmatch(r"[a-z][a-z0-9]?|[0-9a-f]{6}", text)}
            try:
                try:
                    before = write_down([list(given), named])
                except CantRecord as error:
                    self.left_out[name] = str(error)
                try:
                    result = function(*given, **named)
                except (ValueError, TypeError, AttributeError, KeyError, ConnectionError) as error:
                    case["refuses"] = str(error)
                    raise
                else:
                    if before is not None:
                        try:
                            case["gives"] = write_down(result)
                        except CantRecord as error:
                            self.left_out[name], before = f"it gives {error}", None
                    return result
                finally:
                    if before is not None:
                        self.add(kind, name, case, before, write_down([list(given), named]), has_state)
            finally:
                if is_outer:
                    clock.at = None

        return noted

    def add(self, kind, name, case, before, after, has_state):
        (given, named), (given_after, named_after) = before, after
        if has_state:
            case["of"] = given.pop(0)
            if (left := given_after.pop(0)) != case["of"]:
                case["left"] = left
        case["given"] = given
        if named:
            case["named"] = named
        # What it changed in what it was given
        if given_after != given:
            case["given_after"] = given_after
        if named_after != named:
            case["named_after"] = named_after
        if name in ("maintenance.view", "maintenance.mark") and (jobs := made_up_jobs()) is not None:
            case["jobs"] = write_down(jobs)
        self.cases[kind].append(case)
        self.note(name)

    def follow(self, merge):
        """Notes the reports that are put together, one after the other."""

        def noted(state, report, partial=False):
            if threading.current_thread() is threading.main_thread():
                if id(state) not in self.sequences:
                    self.sequences[id(state)] = len(self.reports)
                    self.reports.append((state, write_down(state), []))  # `state` is kept so that its id stays its own
                try:
                    self.reports[self.sequences[id(state)]][2].append(write_down(report))
                    self.note("printer reports")
                except CantRecord as error:
                    self.left_out["merge_report"] = str(error)
            return merge(state, report, partial)

        return noted

    def patch(self):
        import printshop  # noqa: F401

        made_up_jobs()
        modules = {name.removeprefix("printshop."): m for name, m in sys.modules.items() if name.startswith("printshop.")}
        for kind, places in WATCHED.items():
            for place, names in places.items():
                module, _, owner = place.partition(".")
                holder = getattr(modules[module], owner) if owner else modules[module]
                for name in names.split():
                    original = getattr(holder, name)  # an error here means that today's server doesn't have it any more
                    noted = self.watch(kind, f"{owner.lower() or module}.{name}", original, bool(owner))
                    if owner:
                        setattr(holder, name, noted)
                    else:
                        self.replace(modules, original, noted)
        self.merge = modules["printer"].merge_report
        self.replace(modules, self.merge, self.follow(self.merge))

    @staticmethod
    def replace(modules, original, noted):
        """Everywhere it was imported to."""
        tests = [module for name, module in sys.modules.items() if name.startswith(("test_", "support"))]
        for module in [*modules.values(), *tests]:
            for name, value in list(vars(module).items()):
                if value is original:
                    setattr(module, name, noted)


# ── the printers' reports, for every model ──


def replay(merge, known, reports):
    """What every model of printer makes of the same reports: [{models, picked, known, desk}], those that agree together."""
    from printshop import maintenance, models, printer, tools

    answers = []
    for name, model in models.MODELS.items():
        for picked in ("", AMS_LITE) if AMS_LITE in model.ams else ("",):
            state, desks, problem = json.loads(json.dumps(known)), [], None
            for report in reports:
                try:
                    merge(state, json.loads(json.dumps(report)), model.partial)
                    desks.append(
                        write_down(
                            {
                                "units": printer.view_ams(state, name, picked),
                                "feeding": printer.feeding(state, name),
                                "job": printer.view_job(state),
                                "nozzles": printer.view_nozzles(state, name),
                                "live": maintenance.live_readings(state, name),
                                "codes": maintenance.health_codes(state),
                                "dryer": printer.has_dryer(state),
                                "moving": tools.is_moving(state),
                            }
                            | (
                                {
                                    "tools": printer.view_tools(state, name, printer.view_ams(state, name, picked)),
                                    "fitted": tools.fitted(state, model.tools),
                                }
                                if model.tools
                                else {}
                            )
                        )
                    )
                except Exception as error:
                    problem = type(error).__name__
                    break
            # Only what's different from the one before
            desks = [None if i and desk == desks[i - 1] else desk for i, desk in enumerate(desks)]
            answer = {"desks": desks, "known": state} | ({"problem": problem} if problem else {})
            same = next((a for a in answers if json.dumps(a[1]) == json.dumps(answer)), None)
            if same:
                same[0].append([name, picked])
            else:
                answers.append(([[name, picked]], answer))
    return [{"models": which} | answer for which, answer in answers]


def tables():
    """What today's server has written out about each model, and Bambu's colors."""
    from printshop import catalog, models

    tables = [{"call": "models.MODELS", "given": [name], "gives": write_down(model)} for name, model in models.MODELS.items()]
    return [*tables, {"call": "catalog.CATALOG", "given": [], "gives": write_down(catalog.CATALOG)}]


# ── writing the files ──


def without_chance(case):
    """The case without what's different every time: ids by where they first appear, and times by how long before or after."""
    at, ids = case.get("now") or 0, {}
    today = datetime.date.fromtimestamp(at).isoformat()

    def clean(value, key=""):
        if isinstance(value, dict):
            return {clean(k): clean(v, k) for k, v in value.items()}
        if isinstance(value, list):
            return [clean(item, key) for item in value]
        if isinstance(value, str):
            if WRITTEN_TIME.fullmatch(value):
                return clean(datetime.datetime.fromisoformat(value).timestamp())
            if value.startswith(today):
                return "today" + value[10:]
            return ID.sub(lambda found: ids.setdefault(found[0], f"#{len(ids)}"), value)
        if isinstance(value, (int, float)) and not isinstance(value, bool) and at and value > 1e9 and abs(value - at) < A_WHILE:
            return f"now{(value - at + 1.5) // 10 * 10:+}"  # tests count from a moment earlier, in whole seconds
        return round(value, 4) if isinstance(value, float) else value

    return json.dumps(clean({key: value for key, value in case.items() if key != "now"}), sort_keys=True)


def save(kind, cases):
    """Without repeats, and keeping the words of what was already there."""
    path = RECORDED / f"{kind.replace(' ', '-')}.json"
    known = {}
    if path.exists():
        known = {without_chance(case): case for case in json.loads(path.read_text())["cases"]}
    chosen, too_large = {}, 0
    for case in cases:
        key = without_chance(case)
        if len(key) > LARGEST:
            too_large += 1
        elif key not in chosen:
            chosen[key] = known.get(key, case)
    lines = sorted(json.dumps(case, ensure_ascii=False) for case in chosen.values())
    head = json.dumps({"what": kind, "from": os.environ["MADE_FROM"], "zone": os.environ["TZ"]})[:-1]
    text = head + ', "cases": [\n' + ",\n".join(lines) + "\n]}\n"
    old = path.read_text() if path.exists() else ""
    if old.partition("\n")[2] != text.partition("\n")[2]:  # the commit alone is no reason to change it
        path.write_text(text)
    new = len(chosen.keys() - known.keys())
    print(f"{kind:16}{len(chosen):6} recordings {len(text) // 1000:6} kB{new:6} new{len(known.keys() - chosen.keys()):6} gone", end="")
    print(f"{too_large:6} too large" if too_large else "")


def main():
    go_inside(server=False)
    time.time, datetime.date, datetime.datetime = now, Date, DateTime
    zipfile.time = types.SimpleNamespace(time=now, localtime=lambda _: (2026, 1, 1, 0, 0, 0))  # or every archive is new
    sys.path[:0] = [str(ROOT / "tests"), str(ROOT / "app")]
    suite = unittest.TestLoader().discover(str(ROOT / "tests"))
    tests = sorted(set(tests_in(suite)))
    recorder = Recorder()
    recorder.patch()

    class Result(unittest.TextTestResult):
        def startTest(self, test):
            recorder.test = test.id()
            super().startTest(test)

        def stopTest(self, test):
            recorder.test = None
            super().stopTest(test)

    with contextlib.redirect_stdout(io.StringIO()):  # the server's log
        sys.setprofile(recorder.profile)
        result = unittest.TextTestRunner(resultclass=Result, verbosity=0).run(suite)
        sys.setprofile(None)
    if not result.wasSuccessful():
        sys.exit("Today's tests fail, so nothing was recorded")

    for kind, cases in recorder.cases.items():
        save(kind, cases)
    save("models", tables())
    sequences = {}
    for _, known, reports in recorder.reports:
        sequences.setdefault(json.dumps([known, reports], sort_keys=True), (known, reports))
    save("printer reports", [{"known": k, "reports": r, "for": replay(recorder.merge, k, r)} for k, r in sequences.values()])
    note_tests(tests, recorder)
    MADE_FROM.write_text(os.environ["MADE_FROM"] + "\n")
    for name, why in sorted(recorder.left_out.items()):
        print(f"not all calls of {name} could be recorded: {why}")


def tests_in(suite):
    for test in suite:
        yield from tests_in(test) if isinstance(test, unittest.TestSuite) else [test.id()]


def note_tests(tests, recorder):
    """
    What takes the place of each test, in tests.json. Recordings do if everything the test asks of the server is recorded.
    What was filled in by hand stays: "case: ..." for one in cases/, and "rust: ..." for a test of the new server.
    """
    known = json.loads(TESTS.read_text()) if TESTS.exists() else {}
    listed, covered = {}, 0
    for test in tests:
        others = {name for name in recorder.others.get(test, ()) if not name.endswith(".__init__")} - ONLY_LOOKING
        if not others and test not in recorder.covers and test.startswith(("test_models.", "test_maintenance.")):
            recorder.note_in(test, "models.MODELS")  # it's about what's written out in the tables
        by_hand = [entry for entry in known.get(test, []) if not entry.startswith("recorded: ")]
        recorded = [] if others else [f"recorded: {name}" for name in sorted(recorder.covers.get(test, ()))]
        listed[test] = recorded + by_hand
        covered += bool(recorded)
    lines = [f"{json.dumps(test)}: {json.dumps(places, ensure_ascii=False)}" for test, places in listed.items()]
    TESTS.write_text("{\n" + ",\n".join(lines) + "\n}\n")
    print(f"recordings take the place of {covered} of {len(listed)} tests")
    for test in known.keys() - listed.keys():
        print(f"{test} is gone")


if __name__ == "__main__":
    main()
