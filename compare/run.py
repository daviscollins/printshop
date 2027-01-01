#!/usr/bin/env python3
"""
Starts today's server and the new one on copies of the same made-up data, does the same things with both, and names every
difference in their answers, their files and what they asked of the printer, Bambu and GitHub. Needs only Docker.

  compare/run.py              every case. Ends with an error if anything is different or missing
  compare/run.py --so-far     the same, but what isn't built yet is no error
  compare/run.py weigh        only the cases with "weigh" in their name
"""

import ast
import copy
import json
import re
import sys
import tempfile
import time
import traceback
from concurrent.futures import ThreadPoolExecutor
from fnmatch import fnmatchcase
from pathlib import Path

import types_check
from container import PYTHON, ROOT, go_inside
from same import Comparison
from servers import NOT_BUILT, PATIENCE, Broken, Server, add_addresses, make_certificates, prepare_app

HERE = ROOT / "compare"
ROUTES = ROOT / "specs/016-rust-server/contracts/http-routes.md"
RECORDINGS = ROOT / "server/rules/tests/recorded/built.json"
AT_ONCE = 8  # cases. Most of the time they wait
METHODS = ("get", "head", "post", "put")
USES = {"says": "printer", "hangs_up": "printer", "sends": "printer", "falls_silent": "printer", "helper": "helper"}  # steps that need a stand-in the server talks to
LOOKED_AT = ("/api/state", "/api/projects", "/api/usage", "/api/setup", "/api/guests", "/api/settings")


class Result:
    def __init__(self, case, role):
        self.name, self.role = case["name"], role
        self.differences = []  # [(place, today's, the new one's)]
        self.missing = []  # what isn't built
        self.missing_parts = set()  # the same, of answers and files that are there
        self.routes, self.files = set(), set()
        self.answers = []  # [(route, what the new server said)]

    def differ(self, place, found):
        self.differences += [(f"{place}: {where}" if where else place, today, new) for where, today, new in found]


def texts_in(value):
    """Every text in there, fields' names too, and the parts of names that could be ids."""
    if isinstance(value, dict):
        for key, item in value.items():
            yield str(key)
            yield from texts_in(item)
    elif isinstance(value, list):
        for item in value:
            yield from texts_in(item)
    elif isinstance(value, str):
        yield value
        yield from re.findall(r"[0-9a-f]{6,64}", value)


def leave_out(value, place):
    """Takes "printers[].care" out of an answer or a file, wherever it's in there. Returns whether it was."""
    first, _, rest = place.partition(".")
    name, holds = first.removesuffix("[]"), first.endswith("[]")
    if not isinstance(value, dict) or name not in value:
        return False
    if not rest:
        del value[name]
        return True
    return any([leave_out(item, rest) for item in (value[name] if holds else [value[name]])])


def find(value, place):
    """What's at "spools[0].id". None if it isn't there."""
    for name, index in re.findall(r"([^.\[\]]+)|\[(-?\d+)\]", place):
        try:
            value = value[int(index)] if index else value[name]
        except (KeyError, IndexError, TypeError):
            return None
    return value


class Run:
    """One case, as one kind of visitor, with both servers."""

    def __init__(self, case, role, today, new, built, certificates):
        self.case, self.role, self.built, self.result = case, role, built, Result(case, role)
        case["now"] = time.time()
        self.today, self.new = (Server(program, app, case, certificates) for program, app in (today, new))
        self.both, self.todays_way = (self.today, self.new), today
        self.before = self.today.files()
        self.known = set(texts_in([case, self.before]))
        self.comparison = Comparison(self.known, case["now"])

    def go(self):
        try:
            if self.case.get("refuses"):
                return self.compare_refusals()
            for site in ("bambu", "github"):
                if self.case.get(site) and site not in self.built["talks to"]:
                    self.result.missing.append(f"talking to {site}")
                    return self.result
            for server in self.both:
                server.start()
            self.settle()
            if not all(self.step(number, step) for number, step in enumerate(self.case["steps"], 1)):
                return self.result
            for server in self.both:
                server.wait_until_quiet()
            self.compare_what_was_asked()
            for server in self.both:
                server.stop()
            self.compare_files()
            if not (self.result.differences or self.result.missing or self.result.missing_parts):
                self.go_back()
            return self.result
        finally:
            for server in self.both:
                server.close()

    def settle(self):
        if "printer" in self.built["talks to"]:
            with ThreadPoolExecutor(2) as pool:  # at once, or the second is later with all that follows
                list(pool.map(lambda server: server.settle(), self.both))

    def compare_refusals(self):
        """Neither may start, as when a file is damaged that it would write over."""
        started = []
        for server in self.both:
            try:
                server.start()
                started.append("starts")
            except Broken:
                started.append("refuses")
            server.stop()
        name = f"data/{self.case['refuses']}"
        if started[1] == "starts" and not self.built_files(name):
            self.result.missing.append(f"saving {name}")
            return self.result
        self.result.differ("starting", [("", "refuses", did) for did in started if did != "refuses"])
        self.compare_files()
        return self.result

    def step(self, number, step):
        """Returns whether to go on. There's no use in it once something isn't built."""
        for use, stand_in in USES.items():
            if use in step and stand_in not in self.built["talks to"]:
                self.result.missing.append(f"talking to the {stand_in}")
                return False
        method = next((method for method in METHODS if method in step), None)
        if method:
            return self.ask(number, step, method.upper())
        for server in self.both:
            if "says" in step:
                server.say(step["printer"], step["says"])
            elif "hangs_up" in step:
                server.printers[step["hangs_up"]].hang_up()
            elif "sends" in step:
                server.printers[step["printer"]].send_raw(bytes.fromhex(step["sends"]))
            elif "falls_silent" in step:
                server.printers[step["falls_silent"]].is_silent = True
            elif "at_once" in step:
                self.at_once(number, server, step["at_once"])
            elif "bambu" in step:
                server.bambu.replies |= step["bambu"]
            elif "github" in step:
                server.github.replies |= step["github"]
            elif "helper" in step:
                server.helper.say(**server.fill_in(step["helper"]))
            elif "write" in step:
                contents = step.get("contents")
                if "changes" in step:  # the rest stays, such as the fingerprints of this run's printers
                    contents = json.loads((server.folder / step["write"]).read_text()) | step["changes"]
                server.write(step["write"], contents, step.get("file"), step.get("days_old"))
            elif "rename" in step:
                (server.folder / step["rename"]).rename(server.folder / step["to"])
            elif "remove" in step:
                (server.folder / step["remove"]).unlink()
            elif "restart" in step:
                server.stop()
                server.start()
            elif "wait" in step:
                time.sleep(step["wait"] if server is self.both[0] else 0)  # both are running meanwhile
            else:
                raise ValueError(f"{self.case['name']}: there's no step like {step}")
        if "restart" in step:
            self.settle()
        return True

    def at_once(self, number, server, steps):
        """Several devices ask for something at the same moment. What comes of it is up to the steps after this one."""

        def ask(step):
            method = next(method for method in METHODS if method in step)
            return server.ask(method.upper(), step, step.get("as", self.role))["status"]

        with ThreadPoolExecutor(len(steps)) as pool:
            if set(pool.map(ask, steps)) != {200}:
                self.result.differ(f"step {number}", [("", "each is answered", f"not by {server.program[0]}")])

    def without_unbuilt(self, value, name):
        """An answer or a file without the parts of it that the new server doesn't have yet, which it's noted for."""
        for place in self.built.get("without", {}).get(name, []):
            if leave_out(value, place):
                self.result.missing_parts.add(f"{place} in {name.removeprefix('GET ')}")
        return value

    def ask(self, number, step, method):
        role, path = step.get("as", self.role), step[method.lower()]
        if role not in self.built["visitors"]:
            self.result.missing.append(f"knowing the {role}")
            return False
        until, end = step.get("until"), time.time() + PATIENCE
        route = route_of(method, self.both[0].fill_in(path))
        while True:
            answers = [server.ask(method, step, role) for server in self.both]
            body = answers[1]["body"]
            if answers[1]["status"] == 501 and isinstance(body, dict) and body.get("error") == NOT_BUILT:
                self.result.missing.append(route_of(method, path) or f"{method} {path}")
                return False
            if not until or all(find(a["body"], place) == value for a in answers for place, value in until.items()):
                break
            if time.time() > end:
                came_to = [{place: find(answer["body"], place) for place in until} for answer in answers]
                if came_to[0] != until:
                    raise Broken(f"step {number}: today's server never comes to {until}, only to {came_to[0]}")
                self.result.differ(f"step {number}", [("until", *came_to)])
                break
            time.sleep(0.1)
        found = self.comparison.differences(*(self.without_ignored(self.trimmed(answer, route, role), step) for answer in answers))
        self.result.differ(f"step {number}, {method} {path}", found)
        for server, answer in zip(self.both, answers):
            for name, place in step.get("keep", {}).items():
                place, _, after = place.partition(" after ")  # such as "url after #guest="
                found_there = find(answer if place.startswith("headers.") else answer["body"], place)
                server.kept[name] = found_there.partition(after)[2] if after and found_there else found_there
        if not found and answers[0]["status"] < 400 and route:
            self.result.routes.add(route)
            self.result.answers.append((route, answers[1]["body"]))
        if method == "POST":
            self.settle()
        return True

    def trimmed(self, answer, route, role):
        self.without_unbuilt(answer["body"], route)
        if role == "guest":
            self.without_unbuilt(answer["body"], f"{route} as a guest")
        return answer

    @staticmethod
    def without_ignored(answer, step):
        for place in step.get("ignore", []):  # with a reason beside it, in the case
            parent, _, name = place.rpartition(".")
            holder = find(answer["body"], parent) if parent else answer["body"]
            if isinstance(holder, dict):
                holder.pop(name, None)
        return answer

    def compare_what_was_asked(self):
        end = time.time() + 3
        while True:  # a stand-in can notice a moment later that a connection ended
            today, new = (server.notes() for server in self.both)
            if all(len(today[name]) == len(new[name]) for name in today) or time.time() > end:
                break
            time.sleep(0.05)
        for name, asked in today.items():
            kind = "printer" if name.startswith("the printer") else name
            if kind not in self.built["talks to"]:
                if asked or new[name]:
                    self.result.missing.append(f"talking to the {kind}")
                continue
            # In the order it was asked in, whatever else was going on
            self.result.differ(f"what {name} was asked", self.comparison.differences(asked, new[name]))

    def compare_files(self):
        today, new = (server.files() for server in self.both)
        for files in (today, new):  # these say when it was started, which isn't the servers' doing
            files.pop("data/updates.json", None) if not self.case.get("checks_updates") else None
        for name in [name for name in today if name not in self.built_files(name)]:
            if today[name] != self.before.get(name) or today[name] != new.get(name):
                self.result.missing.append(f"saving {name}")
            today.pop(name)
            new.pop(name, None)
        for files in (today, new):
            for name, file in files.items():
                self.without_unbuilt(file.get("contents"), name)
        found = self.comparison.differences(today, new, ordered=True)
        self.result.differ("files", found)
        if not found:
            changed = {name for name in today.keys() | self.before.keys() if today.get(name) != self.before.get(name)}
            self.result.files |= {name.removeprefix("data/") for name in changed}

    def built_files(self, name):
        """The name again if the new server takes care of that file by now."""
        return [name] if any(fnmatchcase(name, pattern) for pattern in self.built["files"]) else []

    def go_back(self):
        """Today's server, started on what each of them left, says the same. A case can go on from there with `afterwards`."""
        answers = []
        for server in self.both:
            server.program = self.todays_way[0]
            goes_on = "afterwards" in self.case
            for printer in server.printers.values() if not goes_on else ():
                printer.close()
            server.start()
            if goes_on:
                server.settle()
            seen = {}
            for path in LOOKED_AT:
                seen[path] = server.request("GET", path, {"Host": "localhost"})["body"]
            if isinstance(seen["/api/state"], dict):
                for desk in seen["/api/state"].get("printers", []):
                    desk.pop("printer")  # it's only just looking for it
                seen["/api/state"].pop("cloud", None)
            answers.append(seen)
        self.result.differ("going back", self.comparison.differences(*answers))
        for number, step in enumerate(self.case.get("afterwards", []), 1):
            self.step(f"{number} after going back", step)
        if "afterwards" in self.case:
            for server in self.both:
                server.stop()
            self.compare_files()


# ── what there is to cover ──


def routes_in(text):
    """["GET /api/state", …] from the tables in http-routes.md."""
    found = []
    for section in text.split("\n## ")[1:]:
        method = "GET" if section.startswith("Looking") else "POST" if section.startswith("Changing") else None
        if not method:
            continue
        for row in re.findall(r"^\| (.*?) \|", section, re.MULTILINE):
            before = "/"
            for name in re.findall(r"`([^`]+)`", row):
                before = name if name.startswith("/") else before.rpartition("/")[0] + "/" + name
                found.append(f"{method} {before}")
    return found


ALL_ROUTES = routes_in(ROUTES.read_text())


def route_of(method, path):
    path, method = path.partition("?")[0], "GET" if method == "HEAD" else method
    for route in ALL_ROUTES:
        way, _, pattern = route.partition(" ")
        start, _, rest = pattern.partition("<")
        if way == method and (path == pattern or (rest and path.startswith(start) and path != start)):
            return route
    return None


def todays_tests():
    found = set()
    for file in (PYTHON / "tests").glob("test_*.py"):
        for holder in ast.parse(file.read_text()).body:
            if isinstance(holder, ast.ClassDef):
                names = [item.name for item in holder.body if isinstance(item, ast.FunctionDef) and item.name.startswith("test")]
                found |= {f"{file.stem}.{holder.name}.{name}" for name in names}
    return found


def rust_tests():
    """{"files::a_power_cut…"} of the new server: the file it's in, and its name."""
    found = set()
    for file in (ROOT / "server").glob("*/**/*.rs"):
        stem = file.parent.name if file.stem == "mod" else file.stem
        found |= {f"{stem}::{name}" for name in re.findall(r"#\[test\]\s+fn (\w+)", file.read_text())}
    return found


def check_tests(listed, passed, cases):
    """What takes the place of today's tests. -> (those that aren't replaced yet, what's wrong with the list)"""
    recorded, ours, wrong, unreplaced = set(json.loads(RECORDINGS.read_text())), rust_tests(), [], []
    now = todays_tests()
    wrong += [f"{test} is new, and isn't in tests.json" for test in sorted(now - listed.keys())]
    wrong += [f"{test} is in tests.json, and isn't there any more" for test in sorted(listed.keys() - now)]
    for test, places in listed.items():
        ready = []
        for place in places:
            kind, _, name = place.partition(": ")
            if kind == "case" and name not in cases:
                wrong.append(f"{test}: there's no case called {name}")
            if kind == "rust" and name not in ours:
                wrong.append(f"{test}: the new server has no test {name}")
            ready.append(name in {"recorded": recorded, "case": passed, "rust": ours}.get(kind, ()))
        if not ready or not all(ready):
            unreplaced.append(test)
    return unreplaced, wrong


# ── accepted differences ──


def set_aside(results, accepted):
    """Takes the accepted differences out of the results. -> [(entry, how many it matched)]"""
    used = [0] * len(accepted)
    for result in results:
        left = []
        for place, today, new in result.differences:
            for number, entry in enumerate(accepted):
                if fnmatchcase(result.name, entry["case"]) and fnmatchcase(place, entry["place"]):
                    if all(name not in entry or entry[name] == value for name, value in (("today", today), ("new", new))):
                        used[number] += 1
                        break
            else:
                left.append((place, today, new))
        result.differences = left
    return list(zip(accepted, used))


# ── the whole thing ──


def load_cases(wanted=()):
    cases = []
    for file in sorted((HERE / "cases").rglob("*.json")):
        cases += json.loads(file.read_text())
    names = [case["name"] for case in cases]
    if repeated := {name for name in names if names.count(name) > 1}:
        sys.exit(f"Two cases have the same name: {', '.join(repeated)}")
    return [case for case in cases if not wanted or any(word in case["name"] for word in wanted)]


def run_all(cases, today, new, built):
    """`today` and `new` are each (the command that starts it, the folder with its page)."""
    add_addresses()
    certificates = make_certificates(Path(tempfile.mkdtemp()))

    def run(chosen):
        case, role = chosen
        for last in (False, True):
            try:
                begun = time.time()
                result = Run(copy.deepcopy(case), role, today, new, built, certificates).go()
                if "--times" in sys.argv:
                    print(f"{time.time() - begun:5.1f} s  {case['name']}, as {role}")
            except Exception:
                result = Result(case, role)
                result.differences = [("it couldn't be run", "", traceback.format_exc(limit=-3))]
            # Two servers can be a moment apart, as when an hour is just over. What's really different is so again
            if last or not result.differences:
                return result
            if "--why" in sys.argv:
                print(f"again: {case['name']}, as {role}: {[(place, short(a), short(b)) for place, a, b in result.differences[:3]]}")

    chosen = [(case, role) for case in cases for role in as_list(case.get("as", "owner"))]
    chosen.sort(key=lambda chosen: -sum(step.get("wait", 0) for step in chosen[0]["steps"]))  # nobody waits for the slow ones
    with ThreadPoolExecutor(AT_ONCE) as pool:
        return list(pool.map(run, chosen))


def as_list(value):
    return value if isinstance(value, list) else [value]


def short(value):
    text = value if isinstance(value, str) else json.dumps(value, ensure_ascii=False)
    return text if len(text) < 160 or text.startswith("Traceback") else text[:157] + "…"


def main():
    go_inside()
    so_far, wanted = "--so-far" in sys.argv, [word for word in sys.argv[1:] if not word.startswith("--")]
    app = Path(tempfile.mkdtemp())
    prepare_app(app)
    built = json.loads((HERE / "built.json").read_text())
    begun, cases = time.time(), load_cases(wanted)
    results = run_all(cases, (["python", "-B", str(app / "server.py")], app), (["printshop", "serve"], app), built)
    accepted = set_aside(results, json.loads((HERE / "accepted.json").read_text()))
    sys.exit(report(results, accepted, cases, so_far, bool(wanted), time.time() - begun))


def report(results, accepted, cases, so_far, is_part, took):
    different = [(result, difference) for result in results for difference in result.differences]
    missing = {}
    for result in results:
        for what in {*result.missing, *result.missing_parts}:
            missing.setdefault(what, set()).add(result.name)
    passed = {case["name"] for case in cases} - {r.name for r in results if r.differences or r.missing or r.missing_parts}
    names = {case["name"] for case in cases}

    print(f"cases      {len(passed):3} of {len(cases):3}   {took:.0f} s")
    problems = []
    if not is_part:
        routes = {route for result in results for route in result.routes}
        files = {file for result in results for file in result.files}
        expected = set(re.findall(r'=> "(\w+\.json)"', (ROOT / "server/rules/src/shop.rs").read_text()))
        listed = json.loads((HERE / "tests.json").read_text())
        not_replaced, problems = check_tests(listed, passed, names)
        print(f"tests      {len(listed) - len(not_replaced):3} of {len(listed):3}   {sum(not places for places in listed.values())} have nothing planned")
        print(f"routes     {len(routes):3} of {len(ALL_ROUTES):3}")
        print(f"files      {len(files & expected):3} of {len(expected):3}")
        unasked = types_check.write(answer for result in results for answer in result.answers)
        if not so_far:
            problems += [f"no case has an answer to {route}, for types.ts" for route in unasked]
            uncovered = [*not_replaced, *(route for route in ALL_ROUTES if route not in routes), *sorted(expected - files)]
            problems += [f"nothing covers {what}" for what in uncovered]
    print(f"different  {len(different):3}")
    for result, (place, today, new) in different:
        print(f"  {result.name}, as {result.role}, {place}\n    today  {short(today)}\n    new    {short(new)}")
    print(f"missing    {len(missing):3}")
    for what, where in sorted(missing.items(), key=lambda item: (-len(item[1]), item[0])):
        print(f"  {what:52} {len(where)} {'case' if len(where) == 1 else 'cases'}")
    waiting = [entry for entry, _ in accepted if not entry.get("approved")]
    if waiting:
        print(f"accepted   {len(waiting):3} wait for the owner's approval")
        problems += [] if so_far else ["the owner hasn't approved every accepted difference"]
    ran_through = {result.name for result in results if not result.missing}
    for entry, count in accepted:
        could = any(fnmatchcase(name, entry["case"]) for name in ran_through)
        if not count and could and not is_part:
            problems.append(f"accepted.json: nothing is like this any more: {entry['case']}, {entry['place']}")
    for problem in problems:
        print(f"✗ {problem}")
    return 1 if different or problems or (missing and not so_far) else 0


if __name__ == "__main__":
    main()
