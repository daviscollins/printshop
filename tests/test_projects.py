import json
import shutil
import threading
import time
import unittest
from unittest import mock

import support
from printshop import threemf
from printshop.model_names import group, version_label
from printshop.project_folder import Problem, put_in
from printshop.print_log import PrintLog
from printshop.projects import Projects
from printshop.saves import SAVES_PER_FILE

ROLLER, FLAT = "Roller/roller_v1.3mf", "Roller/roller_flat_side.3mf"


class NamesTest(unittest.TestCase):
    def test_versions_of_a_part_share_its_name(self):
        groups = group(["puppy_110mm.3mf", "puppy_v3.3mf", "Puppy ears small.stl", "base.stl", "ToothpasteCap.stl"])
        self.assertEqual(
            groups,
            {
                "puppy_110mm.3mf": "puppy",
                "puppy_v3.3mf": "puppy",
                "Puppy ears small.stl": "Puppy ears small",
                "base.stl": "base",
                "ToothpasteCap.stl": "Toothpaste Cap",
            },
        )

    def test_longer_names_join_the_part_they_start_with(self):
        groups = group(["paste_roller_cap.3mf", "paste_roller_cap_flat_side.3mf", "paste_box.stl"])
        self.assertEqual(set(groups.values()), {"paste roller cap", "paste box"})
        self.assertEqual(version_label("paste_roller_cap_flat_side.3mf", "paste roller cap"), "flat side")


class ThreeMFTest(support.TestInFolder):
    def read(self, **options):
        file = self.folder / "model.3mf"
        file.write_bytes(support.make_3mf(**options))
        return threemf.read(file)

    def test_what_it_shows(self):
        info = self.read()
        self.assertEqual(info["filaments"], [{"line": "PLA Basic", "bambu": True, "hex": "#FF0000", "clear": False}])
        self.assertEqual((info["plates"], info["names"], info["thumb"]), (1, ["ears"], support.PNG))
        self.assertEqual(info["meta"], {"title": "Puppy & co"})

    def test_painted_models_show_every_filament(self):
        self.assertEqual(len(self.read(shape='<triangle paint_color="4"/>')["filaments"]), 2)

    def test_changes_between_versions(self):
        old = self.read(settings={"layer_height": "0.2", "enable_support": "0"})
        new = self.read(settings={"layer_height": "0.16", "enable_support": "1"}, shape="b")
        self.assertEqual(
            threemf.changes(old, new),
            [["Model data", "", "changed"], ["Layer height", "0.2 mm", "0.16 mm"], ["Supports", "off", "on"]],
        )


class ProjectsTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.root, self.data = self.folder / "prints", self.folder / "data"
        self.data.mkdir()
        support.write_file(self.root / ROLLER, support.make_3mf(), age=200)
        support.write_file(self.root / FLAT, support.make_3mf(shape="b"), age=100)
        support.write_file(self.root / "Hidden/thing.stl")
        support.write_file(self.root / "Hidden/project.json", b'{"secret": true}')
        support.write_file(self.root / "loose.stl", b"solid loose")
        self.projects = Projects(self.root, self.data)
        self.projects.scan()

    def view(self, name="Roller"):
        return next((p for p in self.projects.view([])["projects"] if p["id"] == name), None)

    def versions(self, name="Roller"):
        return {f["path"]: f for part in self.view(name)["parts"] for f in part["versions"]}

    def notes(self, name="Roller"):
        return json.loads((self.root / name / "project.json").read_text())

    def test_the_newest_version_that_worked_is_current(self):
        self.assertTrue(self.versions()[FLAT]["current"])
        self.projects.edit_file({"path": FLAT, "result": "failed"})
        self.assertTrue(self.versions()[ROLLER]["current"])
        self.projects.edit_file({"path": FLAT, "current": True, "siblings": ["roller_v1.3mf"]})
        self.assertTrue(self.versions()[FLAT]["current"])

    def test_saving_over_a_file_keeps_the_old_one(self):
        old = (self.root / ROLLER).read_bytes()
        support.write_file(self.root / ROLLER, support.make_3mf(shape="c"))
        self.projects.scan()
        save = self.versions()[ROLLER]["saves"][0]
        restored = self.projects.restore({"path": ROLLER, "sha": save["sha"]})["name"]
        self.assertTrue(restored.startswith("roller_v1 (from "), restored)
        self.assertEqual((self.root / "Roller" / restored).read_bytes(), old)

    def test_a_renamed_file_keeps_its_notes_and_history(self):
        self.projects.edit_file({"path": ROLLER, "note": "Too loose"})
        (self.root / ROLLER).rename(self.root / "Roller/roller_v2.3mf")
        self.projects.scan()
        self.assertEqual(self.versions()["Roller/roller_v2.3mf"]["note"], "Too loose")
        self.assertEqual(self.view()["removed"], [])

    def test_a_removed_file_can_be_put_back(self):
        contents = (self.root / ROLLER).read_bytes()
        (self.root / ROLLER).unlink()
        self.projects.scan()
        removed = self.view()["removed"][0]
        self.projects.restore({"path": ROLLER, "sha": removed["sha"]})
        self.assertEqual((self.root / ROLLER).read_bytes(), contents)

    def test_added_files_never_replace_one(self):
        source = self.folder / "upload"
        source.write_bytes(b"new")
        self.assertEqual(self.projects.add_file(source, "Roller", "ROLLER_v1.3mf"), {"name": "ROLLER_v1 2.3mf"})

    def test_a_file_that_appears_while_one_is_added_is_not_replaced(self):
        source = self.folder / "upload"
        source.write_bytes(b"mine")
        copy = shutil.copyfile

        def slow_copy(*args):
            copy(*args)
            (self.root / "Roller/new.stl").write_bytes(b"theirs")

        with mock.patch("printshop.project_folder.shutil.copyfile", slow_copy):
            added = self.projects.add_file(source, "Roller", "new.stl")
        self.assertEqual(added, {"name": "new 2.stl"})
        self.assertEqual((self.root / "Roller/new.stl").read_bytes(), b"theirs")
        self.assertEqual((self.root / "Roller/new 2.stl").read_bytes(), b"mine")

    def test_a_name_taken_at_the_last_moment_is_not_replaced(self):
        source = self.folder / "upload"
        source.write_bytes(b"mine")
        (self.root / "Roller/new.stl").write_bytes(b"theirs")
        with mock.patch("printshop.project_folder.free_name", side_effect=["new.stl", "new 2.stl"]):
            self.assertEqual(put_in(source, self.root / "Roller", "new.stl"), "new 2.stl")
        self.assertEqual((self.root / "Roller/new.stl").read_bytes(), b"theirs")

    def test_losing_the_history_never_deletes_copies(self):
        for damage in ("{ typo", "[]", None):
            with self.subTest(damage):
                index = self.data / "saves.json"
                copies = {f.name for f in (self.data / "saves").iterdir()}
                self.assertTrue(copies)
                index.unlink() if damage is None else index.write_text(damage)
                for i in range(2):  # the second time, the new history is one that loads
                    projects = Projects(self.root, self.data)
                    support.write_file(self.root / ROLLER, f"save {damage} {i}".encode(), age=-10 * (i + 1))
                    projects.scan()
                self.assertLessEqual(copies, {f.name for f in (self.data / "saves").iterdir()})
                kept = [f.read_text() for f in self.data.glob("saves.unreadable-*.json")]
                self.assertEqual(damage is None or damage in kept, True)

    def test_scans_take_turns(self):
        """A second scan could otherwise delete a copy the first just made and hasn't listed yet."""
        inside, most = [], []
        read = self.projects.folder.list_files

        def slow_read():
            inside.append(1)
            most.append(len(inside))
            time.sleep(0.02)
            inside.pop()
            return read()

        with mock.patch.object(self.projects.folder, "list_files", slow_read):
            scans = [threading.Thread(target=self.projects.scan) for _ in range(4)]
            for scan in scans:
                scan.start()
            for scan in scans:
                scan.join()
        self.assertEqual(most, [1, 1, 1, 1])

    def test_old_copies_are_still_cleared_out(self):
        for i in range(SAVES_PER_FILE + 3):
            support.write_file(self.root / ROLLER, f"save {i}".encode(), age=-10 * (i + 1))
            self.projects.scan()
        listed = self.projects.saves.listed()
        self.assertEqual(len(self.projects.saves.history[ROLLER]), SAVES_PER_FILE)
        self.assertEqual({f.name for f in (self.data / "saves").iterdir()}, listed)

    def test_renaming_a_project_keeps_its_history(self):
        self.projects.edit({"project": "Roller", "name": "Squeezer", "notes": "Works"})
        self.assertEqual(self.view("Squeezer")["notes"], "Works")
        self.assertIn("Squeezer/roller_v1.3mf", self.projects.saves.history)
        with self.assertRaises(Problem):
            self.projects.edit({"project": "Squeezer", "name": "hidden"})

    def test_a_mistyped_project_json_is_never_overwritten(self):
        file = self.root / "Roller/project.json"
        file.write_text('{"notes": "precious",}')
        with self.assertRaises(Problem):
            self.projects.edit({"project": "Roller", "notes": "x"})
        self.assertEqual(file.read_text(), '{"notes": "precious",}')
        self.assertTrue(self.view()["bad"])

    def test_paths_stay_inside_the_folder(self):
        (self.root / "Roller/link.stl").symlink_to("/etc/hosts")
        for path in ("../data", "Roller/../../data", "/etc/hosts", "Roller/link.stl", ".hidden", "", None):
            with self.subTest(path), self.assertRaises(Problem):
                self.projects.folder.path(path)

    def test_a_favorite_follows_a_file_into_a_project(self):
        self.projects.set_favorite({"path": "loose.stl", "on": True})
        self.projects.move({"path": "loose.stl", "project": "Roller"})
        self.assertEqual(self.notes()["files"], {"loose.stl": {"favorite": True}})
        self.projects.set_favorite({"path": "Roller/loose.stl", "on": False})
        self.assertFalse(self.versions()["Roller/loose.stl"]["favorite"])

    def test_guests_see_nothing_secret(self):
        support.write_file(self.root / "Broken/thing.stl", b"solid broken")
        support.write_file(self.root / "Broken/project.json", b"{")
        self.projects.scan()
        guest = self.projects.guest_view([])
        self.assertEqual([p["id"] for p in guest["projects"]], ["Roller"])
        self.assertEqual(self.projects.guest_files([]).paths, {ROLLER, FLAT, "loose.stl"})

    def test_a_print_notes_what_fed_it_and_what_ran_out(self):
        log = self.projects.prints
        job = {"gcode_state": "RUNNING", "subtask_name": "roller", "subtask_id": "7"}
        white = {"a": {"slot": "0-0", "line": "PETG Matte", "color": "White", "hex": ["#FFFFFF"]}}
        gray = {"b": {"slot": "0-1", "line": "PETG Basic", "color": "Gray", "hex": ["#888888"]}}
        self.assertEqual(log.track(job, {}, white, set()), [])
        self.assertEqual(log.track(job, {}, gray, {"0-0"}), ["a"])
        self.assertEqual(log.track(job, {}, gray, {"0-0"}), [])  # said once
        self.assertEqual(log.in_print(), {"a", "b"})  # both, though only one is feeding now
        entry = PrintLog(log.file.parent, log.lock, log.on_change).prints[-1]  # as after a restart
        self.assertEqual((entry["fed"], entry["ran_out"]), (["a", "b"], ["a"]))
        self.assertEqual(entry["rolls"]["a"], {"line": "PETG Matte", "color": "White", "hex": ["#FFFFFF"]})
        log.track(job | {"gcode_state": "FINISH"}, {})
        self.assertNotIn("slots", log.prints[-1])
        self.assertEqual(log.in_print(), set())

    def test_a_slot_emptied_after_the_print_is_not_a_run_out(self):
        log = self.projects.prints
        job = {"gcode_state": "RUNNING", "subtask_name": "roller", "subtask_id": "7"}
        log.track(job, {}, {"a": {"slot": "0-0", "line": "", "color": "", "hex": []}}, set())
        self.assertEqual(log.track(job | {"gcode_state": "FINISH"}, {}, {}, {"0-0"}), [])
        self.assertEqual(log.prints[-1].get("ran_out", []), [])

    def test_a_nearly_empty_spool_that_makes_it_is_a_win_once(self):
        log = self.projects.prints
        roll = {"slot": "0-0", "line": "PLA", "color": "Red", "hex": [], "edge": True}
        for stage, emptied, wins in (("FINISH", set(), ["a"]), ("FINISH", {"0-0"}, []), ("FAILED", set(), [])):
            with self.subTest(stage=stage, emptied=emptied):
                job = {"gcode_state": "RUNNING", "subtask_name": "roller", "subtask_id": str(len(log.prints) + 1)}
                log.track(job, {}, {"a": roll}, set())
                log.track(job, {}, {}, emptied)
                for _ in range(2):
                    log.track(job | {"gcode_state": stage}, {})
                self.assertEqual(log.prints[-1].get("wins", []), wins)

    def test_every_print_is_kept(self):
        log = self.projects.prints
        log.prints = [{"id": str(n), "name": "old", "ended": 1} for n in range(600)]
        log.start("new", "1", {}, "P2S")
        self.assertEqual(len(log.prints), 601)

    def test_prints_are_matched_to_files(self):
        job = {"gcode_state": "RUNNING", "subtask_name": "roller_flat_side_plate_1", "subtask_id": "7"}
        self.projects.prints.track(job, {"spool": 500})
        self.assertTrue(self.view()["printing"])
        self.projects.prints.track(job | {"gcode_state": "FINISH"}, {"spool": 462})
        entry = self.versions()[FLAT]["prints"][0]
        self.assertEqual((entry["result"], entry["used"]), ("finished", {"spool": 38}))
        self.assertEqual(entry["printer"], "first")

        self.assertFalse(self.view()["won"])
        self.projects.prints.prints[-1]["wins"] = ["spool"]
        self.assertTrue(self.view()["won"])

        self.projects.assign_print({"id": entry["id"], "path": ROLLER})
        self.assertEqual(len(self.versions()[ROLLER]["prints"]), 1)
