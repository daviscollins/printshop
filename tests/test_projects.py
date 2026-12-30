import json
import os
import shutil
import threading
import time
import unittest
from unittest import mock

import support
from printshop import models, threemf
from printshop.model_names import file_labels, group
from printshop.project_folder import Problem, put_in
from printshop.print_log import PrintLog
from printshop.project_view import find_stock
from printshop.projects import Projects
from printshop.saves import SAVES_PER_FILE

ROLLER, FLAT = "Roller/roller_v1.3mf", "Roller/roller_flat_side.3mf"


class NamesTest(unittest.TestCase):
    def pieces(self, *names, recorded=None):
        """[(piece, how many files)], and checks that the order of the files makes no difference."""
        found = group(list(names), recorded or {})
        self.assertEqual(found, group(list(reversed(names)), recorded or {}))
        self.assertEqual(set(found), set(names))
        by_piece = list(found.values())
        return sorted((name, by_piece.count(name)) for name in set(by_piece))

    def test_different_things_are_different_pieces(self):
        for names in (
            ["Vine_M_Base_Edge_M.3mf", "Vine_M_Bases.3mf", "Vine_M_Classic_S.3mf", "Vine_M_Classic_SET.3mf"],
            ["Fresh Eggs - Carton_V5.1.3mf", "Fresh Eggs - Shell V3.1.3mf", "Fresh Eggs - Fried egg_V3.3mf"],
            ["inner_pot_v9.3mf", "vase.3mf"],
            ["flag_hexagons_final.3mf", "flag_hexagons_regular.3mf"],
            ["chair 1.stl", "chair 2.stl"],
            ["lamp.3mf", "lamp_base.3mf"],
            ["pot.3mf", "old/pot.3mf"],
        ):
            with self.subTest(names[0]):
                self.assertEqual([count for _, count in self.pieces(*names)], [1] * len(names))

    def test_files_that_clearly_belong_together(self):
        for piece, names in {
            "floppy hexagon": ["floppy_hexagon_P2S.3mf", "floppy_hexagon_P2S_v2.3mf"],
            "roller": ["roller.3mf", "roller_P2S_45deg.3mf", "roller_P2S_redesign.3mf", "roller_P2S_silk_0.2mm.3mf"],
            "display": ["display_FINAL.3mf", "display_FINAL_petg_basic.3mf"],
            "pot": ["pot.3mf", "pot.stl", "pot (from Dec 24 3.15 PM).3mf"],
            "Toothpaste Cap": ["ToothpasteCap.stl", "toothpaste_cap_v2.stl"],
        }.items():
            with self.subTest(piece):
                self.assertEqual(self.pieces(*names), [(piece, len(names))])

    def test_every_printer_is_a_mark(self):
        for model in models.MODELS:
            with self.subTest(model):
                self.assertEqual(self.pieces("cup.3mf", f"cup_{model}.3mf"), [("cup", 2)])

    def test_sizes_setups_and_one_put_in_by_hand(self):
        names = ["100mm_P2S", "100mm_P2S_PETG_supports", "100mm_P2S_v3_PLA_slow", "110mm_P2S", "110mm_P2S_v3"]
        names = [f"Puppy_Dog_{n}.3mf" for n in names]
        found = self.pieces(*names, "Puppy_Dog_110mm_P2S_small_ears.3mf", "Geo.3mf", recorded={"Geo.3mf": "Puppy Dog"})
        self.assertEqual(found, [("Puppy Dog", 6), ("Puppy Dog 110mm P2S small ears", 1)])

    def test_a_new_file_joins_a_recorded_piece_unless_it_could_be_two(self):
        one = {"hex.3mf": "tile"}
        self.assertEqual(self.pieces("hex.3mf", "hex_v3.3mf", recorded=one), [("tile", 2)])
        two = one | {"hex_v2.3mf": "mine"}
        found = self.pieces("hex.3mf", "hex_v2.3mf", "hex_v3.3mf", recorded=two)
        self.assertEqual(found, [("hex v3", 1), ("mine", 1), ("tile", 1)])

    def test_names_differ_in_more_than_capitals(self):
        self.assertEqual(self.pieces("a.stl", "b.stl", recorded={"a.stl": "Lid", "b.stl": "lid"}), [("Lid", 2)])
        names = ["flag_final.3mf", "flag_final_petg.3mf", "flag_regular.3mf", "flag_regular_petg.3mf"]
        self.assertEqual(self.pieces(*names), [("flag final", 2), ("flag regular", 2)])

    def test_labels(self):
        for piece, expected in {
            "floppy hexagon": {"floppy_hexagon_P2S.3mf": "P2S", "floppy_hexagon_P2S_v2.3mf": "P2S v2"},
            "pot": {"pot.3mf": "pot 3MF", "pot.stl": "pot STL", "Geo.3mf": "Geo"},
            "renamed": {"cup_v1.3mf": "v1", "cup_v2.3mf": "v2"},
            "anything": {"cup_v1.3mf": "cup v1"},
            "lid": {"lid.stl": "lid STL", "old/lid.stl": "lid STL old"},
        }.items():
            with self.subTest(piece):
                self.assertEqual(file_labels(list(expected), piece), expected)


class StockLookTest(unittest.TestCase):
    def test_stock_is_found_and_colored_as_the_owner_says_it_looks(self):
        spool = {"id": "a", "line": "PLA Basic", "color": "Mine", "hex": ["#000000"], "state": "open", "left": 500}
        wanted = {"line": "PLA Basic", "hex": "#FF0000"}
        self.assertEqual(find_stock(wanted, [spool]), {"have": None})
        have = find_stock(wanted, [spool | {"look": {"hex": ["#FF0000", "#00FF00"]}}])["have"]
        self.assertEqual((have["id"], have["hex"]), ("a", ["#FF0000", "#00FF00"]))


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

    def test_changes_between_files(self):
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

    def files(self, name="Roller"):
        return {f["path"]: f for piece in self.view(name)["pieces"] for f in piece["files"]}

    def pieces(self, name="Roller"):
        """{piece: the names of its files, newest first}"""
        return {p["name"]: [f["name"] for f in p["files"]] for p in self.view(name)["pieces"]}

    def add(self, *names, age=50):
        for name in names:
            support.write_file(self.root / name, name.encode(), age=age)
        self.projects.scan()

    def notes(self, name="Roller"):
        return json.loads((self.root / name / "project.json").read_text())

    def marked(self, name="Roller"):
        return [f["name"] for f in self.files(name).values() if f["current"]]

    # ── the one to print ──

    def test_without_a_mark_the_newest_file_that_worked_stands_for_its_piece(self):
        self.projects.set_piece({"path": FLAT, "join": ROLLER})
        self.assertEqual(self.view()["pieces"][0]["front"], FLAT)
        self.projects.edit_file({"path": FLAT, "result": "failed"})
        self.assertEqual(self.view()["pieces"][0]["front"], ROLLER)
        self.assertEqual(self.pieces(), {"roller v1": ["roller_flat_side.3mf", "roller_v1.3mf"]})
        self.assertEqual(self.marked(), [])  # only the owner marks one

    def test_marking_the_one_to_print(self):
        self.projects.set_piece({"path": FLAT, "join": ROLLER})
        self.projects.edit_file({"path": FLAT, "current": True})
        self.projects.edit_file({"path": ROLLER, "current": True})
        self.assertEqual(self.marked(), ["roller_v1.3mf"])
        self.add("Roller/roller_v3.3mf", age=1)
        self.projects.set_piece({"path": "Roller/roller_v3.3mf", "join": ROLLER})
        self.projects.edit_file({"path": ROLLER, "result": "failed"})
        piece = self.view()["pieces"][0]
        self.assertEqual(piece["front"], ROLLER)
        self.assertEqual(
            [f["name"] for f in piece["files"]], ["roller_v1.3mf", "roller_v3.3mf", "roller_flat_side.3mf"]
        )
        self.projects.edit_file({"path": ROLLER, "current": False})
        self.assertEqual(self.marked(), [])

    def test_marks_in_other_pieces_stay(self):
        self.add("Roller/roller_v2.3mf", "Roller/roller_flat_side_v2.3mf")
        self.projects.edit_file({"path": ROLLER, "current": True})
        self.projects.edit_file({"path": FLAT, "current": True})
        self.assertEqual(sorted(self.marked()), ["roller_flat_side.3mf", "roller_v1.3mf"])

    def test_two_marks_in_one_piece(self):
        """Written by hand, or left from two pieces that got the same name: the newer file has it."""
        both = {"roller_v1.3mf": {"current": True, "part": "a"}, "roller_flat_side.3mf": {"current": True, "part": "b"}}
        support.write_file(self.root / "Roller/project.json", json.dumps({"files": both}).encode())
        self.projects.scan()
        self.assertEqual(self.marked(), [])  # the only file of a piece needs none
        self.projects.set_piece({"path": ROLLER, "name": "b"})
        self.assertEqual(self.marked(), ["roller_flat_side.3mf"])
        self.assertNotIn("current", self.notes()["files"]["roller_v1.3mf"])
        both["roller_v1.3mf"]["part"] = "b"
        support.write_file(self.root / "Roller/project.json", json.dumps({"files": both}).encode(), age=-5)
        self.projects.scan()
        self.assertEqual(self.marked(), ["roller_flat_side.3mf"])
        self.projects.edit_file({"path": FLAT, "current": False})
        self.assertEqual(self.marked(), [])

    def test_a_marked_file_takes_its_mark_to_a_piece_without_one(self):
        self.add("Roller/roller_v2.3mf")
        self.projects.edit_file({"path": ROLLER, "current": True})
        self.projects.set_piece({"path": ROLLER, "join": FLAT})
        self.assertEqual(self.marked(), ["roller_v1.3mf"])

    def test_the_piece_that_changed_last_is_first_whatever_is_marked(self):
        self.add("Roller/roller_v2.3mf", age=10)
        self.projects.edit_file({"path": ROLLER, "current": True})
        self.assertEqual([p["name"] for p in self.view()["pieces"]], ["roller", "roller flat side"])

    def test_differences_name_the_file_they_are_with(self):
        self.assertEqual([f["changes"] for f in self.files().values()], [None, None])
        self.projects.set_piece({"path": FLAT, "join": ROLLER})
        self.projects.edit_file({"path": ROLLER, "current": True})  # the one before it by date, wherever it's listed
        files = self.files()
        self.assertEqual(
            files[FLAT]["changes"], {"than": files[ROLLER]["label"], "list": [["Model data", "", "changed"]]}
        )
        self.assertIsNone(files[ROLLER]["changes"])

    # ── pieces ──

    def test_looking_writes_nothing(self):
        self.assertEqual(self.pieces(), {"roller flat side": ["roller_flat_side.3mf"], "roller v1": ["roller_v1.3mf"]})
        self.assertFalse((self.root / "Roller/project.json").exists())

    def test_together_and_apart_again(self):
        before = {p: p.read_bytes() for p in (self.root / "Roller").iterdir()}
        self.projects.set_piece({"path": FLAT, "join": ROLLER})
        self.assertEqual(self.pieces(), {"roller v1": ["roller_flat_side.3mf", "roller_v1.3mf"]})
        self.projects.set_piece({"path": FLAT, "alone": True})
        self.assertEqual(set(self.pieces()), {"roller flat side", "roller v1"})
        self.assertEqual({p: p.read_bytes() for p in before}, before)

    def test_one_of_its_own_though_its_name_says_otherwise(self):
        self.add("Roller/roller_v2.3mf")
        self.assertEqual(self.pieces()["roller"], ["roller_v2.3mf", "roller_v1.3mf"])
        self.projects.set_piece({"path": "Roller/roller_v2.3mf", "alone": True})
        self.assertEqual(self.pieces()["roller v2"], ["roller_v2.3mf"])
        self.assertEqual(self.pieces()["roller"], ["roller_v1.3mf"])

    def test_taking_out_the_file_that_ties_the_others_together(self):
        self.add("Cap/cap.3mf", "Cap/cap_slow.3mf", "Cap/cap_redesign.3mf")
        self.assertEqual(list(self.pieces("Cap")), ["cap"])
        self.projects.set_piece({"path": "Cap/cap.3mf", "alone": True})
        self.assertEqual(self.pieces("Cap")["cap 2"], ["cap.3mf"])  # its name was taken by the piece it left
        self.assertEqual(len(self.pieces("Cap")["cap"]), 2)

    def test_a_choice_holds_as_files_come_and_go(self):
        self.projects.set_piece({"path": FLAT, "join": ROLLER})
        self.add("Roller/roller_v3.3mf", "Roller/roller.3mf", age=10)
        self.assertEqual(len(self.pieces()["roller v1"]), 4)
        (self.root / ROLLER).unlink()
        (self.root / FLAT).rename(self.root / "Roller/other.3mf")
        self.projects.scan()
        self.assertIn("other.3mf", self.pieces()["roller v1"])

    def test_renaming_a_piece(self):
        self.projects.set_piece({"path": FLAT, "name": "  Lid   one "})
        self.assertIn("Lid one", self.pieces())
        self.projects.set_piece({"path": ROLLER, "name": "lid ONE"})  # the name of another: they become one
        self.assertEqual({k: len(v) for k, v in self.pieces().items()}, {"lid ONE": 2})
        self.projects.set_piece({"path": ROLLER, "name": "x" * 200})
        self.assertEqual(list(self.pieces()), ["x" * 80])

    def test_a_piece_keeps_its_own_mark(self):
        notes = {"files": {"roller_v1.3mf": {"current": True}, "roller_flat_side.3mf": {"current": True, "odd": 1}}}
        support.write_file(self.root / "Roller/project.json", json.dumps(notes | {"mine": 2}).encode())
        self.projects.scan()
        self.projects.set_piece({"path": FLAT, "join": ROLLER})
        self.assertEqual(
            self.notes(),
            {
                "files": {
                    "roller_v1.3mf": {"current": True, "part": "roller v1"},
                    "roller_flat_side.3mf": {"odd": 1, "part": "roller v1"},
                },
                "mine": 2,
            },
        )
        self.projects.set_piece({"path": ROLLER, "alone": True})
        self.assertNotIn("current", self.notes()["files"]["roller_v1.3mf"])

    def test_what_a_piece_refuses(self):
        (self.root / "Roller/photo.jpg").write_bytes(b"x")
        self.projects.scan()
        for body in (
            {"path": FLAT},
            {"path": FLAT, "alone": True, "name": "x"},
            {"path": FLAT, "name": "  "},
            {"path": FLAT, "join": "Hidden/thing.stl"},
            {"path": FLAT, "join": "Roller/gone.3mf"},
            {"path": "Roller/gone.3mf", "alone": True},
            {"path": "Roller/photo.jpg", "alone": True},
            {"path": "loose.stl", "alone": True},
        ):
            with self.subTest(body), self.assertRaises(Problem):
                self.projects.set_piece(body)
        self.projects.set_piece({"path": FLAT, "alone": True})  # it already is
        self.projects.set_piece({"path": FLAT, "join": FLAT})
        self.assertFalse((self.root / "Roller/project.json").exists())
        (self.root / "Roller/project.json").write_text("{ typo")
        with self.assertRaises(Problem):
            self.projects.set_piece({"path": FLAT, "join": ROLLER})
        self.assertEqual((self.root / "Roller/project.json").read_text(), "{ typo")

    def test_a_piece_stays_behind_when_its_file_moves_to_another_project(self):
        self.add("Cap/cap.3mf")
        self.projects.edit_file({"path": FLAT, "note": "Good", "current": True})
        self.projects.set_piece({"path": FLAT, "join": ROLLER})
        self.projects.move({"path": FLAT, "project": "Cap"})
        self.assertEqual(self.notes("Cap")["files"], {"roller_flat_side.3mf": {"note": "Good"}})

    # ── files ──

    def test_saving_over_a_file_keeps_the_old_one(self):
        old = (self.root / ROLLER).read_bytes()
        support.write_file(self.root / ROLLER, support.make_3mf(shape="c"))
        self.projects.scan()
        save = self.files()[ROLLER]["saves"][0]
        restored = self.projects.restore({"path": ROLLER, "sha": save["sha"]})["name"]
        self.assertTrue(restored.startswith("roller_v1 (from "), restored)
        self.assertEqual((self.root / "Roller" / restored).read_bytes(), old)
        self.assertEqual(len(self.pieces()["roller"]), 2)  # in the piece it came from

    def test_a_renamed_file_keeps_its_notes_and_history(self):
        self.projects.edit_file({"path": ROLLER, "note": "Too loose"})
        (self.root / ROLLER).rename(self.root / "Roller/roller_v2.3mf")
        self.projects.scan()
        self.assertEqual(self.files()["Roller/roller_v2.3mf"]["note"], "Too loose")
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
        self.assertFalse(self.files()["Roller/loose.stl"]["favorite"])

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

    def test_a_spool_that_reads_empty_while_printing_is_noted(self):
        log = self.projects.prints
        job = {"gcode_state": "RUNNING", "subtask_name": "roller", "subtask_id": "7"}
        roll = {"slot": "0-0", "line": "PLA", "color": "Red", "hex": [], "edge": True, "empty": False}
        log.track(job, {}, {"a": roll}, set())
        log.track(job, {}, {"a": roll}, set())
        self.assertNotIn("empty", log.prints[-1])
        log.track(job, {}, {"a": roll | {"empty": True}}, set())
        log.track(job | {"gcode_state": "FINISH"}, {})
        self.assertEqual((log.prints[-1]["wins"], log.prints[-1]["empty"]), (["a"], ["a"]))

    def test_a_print_moves_an_idea_to_in_progress(self):
        log, job = self.projects.prints, {"gcode_state": "RUNNING", "subtask_name": "roller_flat_side"}
        self.projects.edit({"project": "Roller", "status": "idea"})
        self.assertEqual(self.view()["status"], "idea")
        log.track(job | {"subtask_id": "1"}, {})
        self.assertTrue(self.projects.asked.is_set())  # so it doesn't wait for the next scan
        self.projects.scan()
        self.assertEqual((self.view()["status"], self.notes()["status"]), ("active", "active"))
        log.track(job | {"subtask_id": "1", "gcode_state": "FINISH"}, {})

        self.projects.edit({"project": "Roller", "status": "idea"})  # by hand, so that print doesn't count anymore
        self.projects.scan()
        self.assertEqual(self.view()["status"], "idea")
        log.track(job | {"subtask_id": "2"}, {})
        self.projects.scan()
        self.assertEqual(self.view()["status"], "active")
        self.assertNotIn("idea_again", self.notes())

    def test_an_idea_printed_before_moves_too_and_nothing_else_does(self):
        self.projects.prints.track({"gcode_state": "RUNNING", "subtask_name": "roller_flat_side"}, {})
        for status, expected in (("idea", "active"), ("paused", "paused"), ("done", "done")):
            with self.subTest(status):
                support.write_file(self.root / "Roller/project.json", json.dumps({"status": status}).encode())
                self.projects.scan()
                self.assertEqual(self.view()["status"], expected)
        support.write_file(self.root / "Other/thing.stl")
        support.write_file(self.root / "Other/project.json", b'{"status": "idea"}')
        self.projects.scan()
        self.assertEqual(self.view("Other")["status"], "idea")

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
        entry = self.files()[FLAT]["prints"][0]
        self.assertEqual((entry["result"], entry["used"]), ("finished", {"spool": 38}))
        self.assertEqual(entry["printer"], "first")

        self.assertFalse(self.view()["won"])
        self.projects.prints.prints[-1]["wins"] = ["spool"]
        self.assertFalse(self.view()["won"])  # nearly empty isn't magic
        self.projects.prints.prints[-1]["empty"] = ["other"]
        self.assertFalse(self.view()["won"])
        self.projects.prints.prints[-1]["empty"] = ["spool"]
        self.assertTrue(self.view()["won"])

        self.projects.assign_print({"id": entry["id"], "path": ROLLER})
        self.assertEqual(len(self.files()[ROLLER]["prints"]), 1)


HILDA = "Gifts/For Leo/Hilda/hilda_v1.3mf"


class GroupedProjectsTest(ProjectsTest):
    """Projects in folders of folders, as spec 016 has them."""

    def setUp(self):
        super().setUp()
        support.write_file(self.root / HILDA, support.make_3mf(), age=80)
        support.write_file(self.root / "Gifts/For Leo/Hilda/project.json", b'{"notes": "Green"}')
        support.write_file(self.root / "Gifts/For Mia/beads.3mf", b"solid beads", age=60)
        self.projects.scan()

    def test_a_project_in_folders_of_folders_is_its_own(self):
        hilda = self.view("Gifts/For Leo/Hilda")
        self.assertEqual([f["path"] for piece in hilda["pieces"] for f in piece["files"]], [HILDA])
        self.assertEqual((hilda["name"], hilda["group"], hilda["notes"]), ("Hilda", "Gifts/For Leo", "Green"))
        ids = [p["id"] for p in self.projects.view([])["projects"]]
        self.assertEqual(sorted(ids), ["Gifts/For Leo/Hilda", "Gifts/For Mia", "Hidden", "Roller"])
        self.assertNotIn("Gifts", ids)  # a folder of folders isn't one big project

    def test_which_project_a_file_is_in(self):
        for path, project in {HILDA: "Gifts/For Leo/Hilda", ROLLER: "Roller", "loose.stl": "", "": ""}.items():
            self.assertEqual(self.projects.project_of(path), project, path)

    def test_two_projects_with_the_same_name(self):
        support.write_file(self.root / "Other/For Leo/Hilda/mini.stl", b"solid mini")
        self.projects.scan()
        both = sorted(p["id"] for p in self.projects.view([])["projects"] if p["name"] == "Hilda")
        self.assertEqual(both, ["Gifts/For Leo/Hilda", "Other/For Leo/Hilda"])

    def test_a_folder_of_files_and_folders_stays_one_project(self):
        support.write_file(self.root / "Mixed/box.stl", b"solid box")
        support.write_file(self.root / "Mixed/Inside/lid.stl", b"solid lid")
        self.projects.scan()
        names = sorted(f["name"] for piece in self.view("Mixed")["pieces"] for f in piece["files"])
        self.assertEqual(names, ["Inside/lid.stl", "box.stl"])

    def test_a_stray_file_doesnt_make_a_group_a_project(self):
        before = sorted(p["id"] for p in self.projects.view([])["projects"])
        for stray in ("Icon\r", "README.txt", "photo.jpg", "hilda.3mf.part", "notes.tmp"):
            support.write_file(self.root / "Gifts" / stray, b"stray")
        self.projects.scan()
        self.assertEqual(sorted(p["id"] for p in self.projects.view([])["projects"]), before)

    def test_a_folder_of_sorted_files_is_one_project(self):
        support.write_file(self.root / "Gifts/Vase/files/vase.stl", b"solid vase")
        support.write_file(self.root / "Gifts/Vase/Images/vase.jpg", support.JPEG)
        support.write_file(self.root / "Gifts/Vase/LICENSE.txt", b"CC")
        self.projects.scan()
        vase = self.view("Gifts/Vase")
        self.assertEqual([f["name"] for piece in vase["pieces"] for f in piece["files"]], ["files/vase.stl"])
        self.assertEqual(sorted(f["name"] for f in vase["files"]), ["Images/vase.jpg", "LICENSE.txt"])

    def test_a_secret_project_stays_secret_when_its_group_gets_a_model(self):
        support.write_file(self.root / "Gifts/For Mia/project.json", b'{"secret": true}')
        support.write_file(self.root / "Gifts/box.stl", b"solid box")
        self.projects.scan()
        self.assertEqual([f["name"] for f in self.files("Gifts/For Mia").values()], ["beads.3mf"])
        self.assertEqual(list(self.files("Gifts")), ["Gifts/box.stl"])  # Hilda has a project.json too
        self.assertNotIn("Gifts/For Mia", [p["id"] for p in self.projects.guest_view([])["projects"]])
        self.assertFalse([p for p in self.projects.guest_files([]).paths if "For Mia" in p])

    def test_an_empty_folder_is_a_project_and_a_folder_of_them_a_group(self):
        (self.root / "Nothing/Someday").mkdir(parents=True)
        self.projects.scan()
        self.assertEqual(self.view("Nothing/Someday")["count"], 0)
        self.assertNotIn("Nothing", [p["id"] for p in self.projects.view([])["projects"]])

    def test_nesting_stops_where_paths_end(self):
        support.write_file(self.root / "a/b/c/d/e/f/g.stl", b"solid deepest")
        support.write_file(self.root / "w/x/y/z/p/f.stl", b"solid deep")
        self.projects.scan()
        ids = [p["id"] for p in self.projects.view([])["projects"]]
        self.assertIn("w/x/y/z/p", ids)  # five folders to a project, six to its file
        self.assertNotIn("a/b/c/d/e", ids)  # past that, nothing inside can be opened
        self.assertEqual(self.projects.view([])["deep"], ["a/b/c/d/e/f"])
        self.assertEqual(self.projects.guest_view([])["deep"], [])

    def test_folders_too_deep_in_a_project_are_told_about(self):
        support.write_file(self.root / "Roller/a/b/c/d/lid.stl", b"solid lid")
        support.write_file(self.root / "Hidden/a/b/c/d/notes.txt", b"no model")
        rev = self.projects.rev
        self.projects.scan()
        self.assertEqual(self.projects.view([])["deep"], ["Roller/a/b/c/d"])
        self.assertGreater(self.projects.rev, rev)

    def test_moving_a_project_keeps_its_notes_history_and_prints(self):
        job = {"gcode_state": "RUNNING", "subtask_name": "hilda_v1", "subtask_id": "9"}
        self.projects.prints.track(job, {})
        self.projects.prints.track(job | {"gcode_state": "FINISH"}, {})
        self.projects.assign_print({"id": self.projects.prints.prints[-1]["id"], "path": HILDA})

        (self.root / "Presents").mkdir()
        (self.root / "Gifts/For Leo").rename(self.root / "Presents/Leo")
        self.projects.scan()

        self.assertIsNone(self.view("Gifts/For Leo/Hilda"))
        moved = self.view("Presents/Leo/Hilda")
        self.assertEqual((moved["notes"], moved["group"]), ("Green", "Presents/Leo"))
        self.assertIn("Presents/Leo/Hilda/hilda_v1.3mf", self.projects.saves.history)
        self.assertNotIn(HILDA, self.projects.saves.history)
        prints = self.files("Presents/Leo/Hilda")["Presents/Leo/Hilda/hilda_v1.3mf"]["prints"]
        self.assertEqual(len(prints), 1)  # the print said to be that file followed it

    def test_renaming_keeps_a_project_in_its_group(self):
        self.projects.edit({"project": "Gifts/For Mia", "name": "Beads", "notes": "Round"})
        self.assertEqual(self.view("Gifts/Beads")["notes"], "Round")
        self.assertFalse((self.root / "Gifts/For Mia").exists())
        self.assertIn("Gifts/Beads/beads.3mf", self.projects.saves.history)
        with self.assertRaises(Problem):
            self.projects.edit({"project": "Gifts/Beads", "name": "for leo"})  # taken, in the same group

    def test_a_new_project_can_go_in_a_group(self):
        made = self.projects.create({"name": "tag", "group": "Gifts/For Leo"})
        self.assertEqual(made, {"id": "Gifts/For Leo/tag", "name": "tag"})
        self.assertTrue((self.root / "Gifts/For Leo/tag/project.json").exists())
        self.assertEqual(self.view("Gifts/For Leo/tag")["status"], "idea")
        for where in ("Roller", "Gifts/For Leo/Hilda", "nope"):
            with self.subTest(where), self.assertRaises(Problem):
                self.projects.create({"name": "x", "group": where})
        with self.assertRaises(Problem):
            self.projects.create({"name": "hilda", "group": "Gifts/For Leo"})  # taken, in the same group

    def test_marks_and_pieces_work_in_a_nested_project(self):
        support.write_file(self.root / "Gifts/For Leo/Hilda/gift_box.3mf", b"solid box", age=20)
        self.projects.scan()
        self.projects.set_piece({"path": "Gifts/For Leo/Hilda/gift_box.3mf", "join": HILDA})
        self.projects.edit_file({"path": HILDA, "current": True})
        self.assertEqual(self.marked("Gifts/For Leo/Hilda"), ["hilda_v1.3mf"])
        self.assertEqual(len(self.pieces("Gifts/For Leo/Hilda")["hilda v1"]), 2)

    def test_a_file_moves_between_nested_projects(self):
        self.projects.edit_file({"path": HILDA, "note": "Green"})
        self.projects.move({"path": HILDA, "project": "Gifts/For Mia"})
        self.assertEqual(self.notes("Gifts/For Mia")["files"], {"hilda_v1.3mf": {"note": "Green"}})

    def test_guests_see_nothing_secret(self):
        support.write_file(self.root / "Broken/thing.stl", b"solid broken")
        support.write_file(self.root / "Broken/project.json", b"{")
        self.projects.scan()
        guest = self.projects.guest_view([])
        self.assertEqual(sorted(p["id"] for p in guest["projects"]), ["Gifts/For Leo/Hilda", "Gifts/For Mia", "Roller"])

    def test_a_project_is_found_while_a_scan_is_going_on_or_has_failed(self):
        folder, found = self.projects.folder, []
        read = os.scandir

        def reading(path):
            found.append(folder.resolve(HILDA)[0])
            if str(path).endswith("Roller"):
                raise PermissionError
            return read(path)

        with mock.patch("printshop.project_folder.os.scandir", reading), self.assertRaises(PermissionError):
            self.projects.scan()
        found.append(folder.resolve(HILDA)[0])
        self.assertEqual(set(found), {"Gifts/For Leo/Hilda"})

    def test_guests_see_no_secret_projects_in_groups(self):
        support.write_file(self.root / "Gifts/For Mia/project.json", b'{"secret": true}')
        self.projects.scan()
        guest = self.projects.guest_view([])
        self.assertEqual(sorted(p["id"] for p in guest["projects"]), ["Gifts/For Leo/Hilda", "Roller"])
