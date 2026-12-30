"""
The "3D Prints" folder in iCloud Drive. Each folder of files in it is a project, and a folder of only folders
holds them, at any depth.

What people write (notes, results, status) lives in a project.json inside each project's folder, so it travels
with it. printshop never deletes anything here and never writes over an existing file, except project.json.
"""

import copy
import json
import os
import re
import shutil
from contextlib import contextmanager
from pathlib import Path

from .common import new_id, write_json
from .model_names import nfc

NOTES = "project.json"
MODELS = {".3mf", ".stl", ".step", ".stp", ".obj", ".f3d", ".scad"}
PICTURES = {".png", ".jpg", ".jpeg", ".webp", ".gif"}
VIDEOS = {".mov", ".mp4", ".m4v", ".webm"}
IGNORED = {NOTES, "Icon\r"}
UNFINISHED = (".tmp", ".part", ".download", ".crdownload")
DEEPEST = 3  # folders inside a project's folder
WHOLE = 6  # the most names a path inside 3D Prints may have, as path() checks

IN_ICLOUD = "This project's notes are still in iCloud, not on the Mac running printshop."
MISTYPED = "project.json has a typo in it, so notes can't be shown or changed until it's fixed."


class Problem(ValueError):
    """Something the page can show as it is."""


def ending(name):
    return os.path.splitext(name)[1].lower()


def is_video(name):
    return ending(name) in VIDEOS


def join_path(project, name):
    return f"{project}/{name}" if project else name


def check_name(name):
    name = nfc(str(name or "")).strip()
    allowed = name and name[0] != "." and not re.search(r"[/\\:\x00-\x1f]", name)
    if not allowed or len(name.encode()) > 200 or name == NOTES:
        raise Problem("That name won't work as a file or folder name")
    return name


def free_name(folder, name):
    """The name, or "name 2" and so on if it's taken."""
    stem, extension = os.path.splitext(name)
    taken = {nfc(f.name).lower() for f in folder.iterdir()}
    candidate, count = name, 2
    while nfc(candidate).lower() in taken:
        candidate, count = f"{stem} {count}{extension}", count + 1
    return candidate


def put_in(file, folder, name):
    """
    Moves a file into a folder, under a name that isn't taken. Returns the name. Other programs save here too, so the
    name is claimed first: that fails if one of them just took it, where a plain rename would replace their file.
    """
    while True:
        free = free_name(folder, name)
        try:
            (folder / free).touch(exist_ok=False)
        except FileExistsError:
            continue
        os.replace(file, folder / free)
        return free


def file_notes(notes):
    """What's written about each file, as {file name: {…}}."""
    files = notes.get("files")
    if not isinstance(files, dict):
        return {}
    return {nfc(name): about for name, about in files.items() if isinstance(about, dict)}


def set_file_note(notes, name, **fields):
    """Writes about one file. Empty values are left out, and so is a file with nothing written about it."""
    files = notes.setdefault("files", {})
    if not isinstance(files, dict):
        raise Problem(MISTYPED)
    about = files.get(nfc(name))
    about = (about if isinstance(about, dict) else {}) | fields
    about = {field: value for field, value in about.items() if value not in ("", None, False)}
    if about:
        files[nfc(name)] = about
    else:
        files.pop(nfc(name), None)


class ProjectFolder:
    def __init__(self, root):
        self.root = Path(root)
        self.notes = {}  # project.json: ((changed, size), contents)
        self._by_first = {}  # {first name: [project paths]}, from the last scan

    # ── finding things ──

    def path(self, relative):
        """A path the browser sent -> a real file inside the folder, or an error."""
        names = str(relative or "").split("/")
        if len(names) > 6 or any(not n or n[0] == "." or "\x00" in n for n in names):
            raise Problem("Unknown file")
        path = self.root
        for name in names:
            path = self.child(path, name)
            if path.is_symlink():
                raise Problem("Unknown file")
        return path

    @staticmethod
    def child(folder, name):
        child = folder / name
        if child.exists() or not folder.is_dir():
            return child
        return next((f for f in folder.iterdir() if nfc(f.name) == nfc(name)), child)

    def project(self, name):
        folder = self.path(name)
        if not folder.is_dir():
            raise Problem("That project folder no longer exists")
        return folder

    def path_of(self, folder):
        """A folder under 3D Prints -> its path as the page knows it, "" for the root."""
        return folder.relative_to(self.root).as_posix()

    def resolve(self, path):
        """-> (the project a path is in, its name inside it), by the last scan. "" for a file outside any."""
        given, best, inside = nfc(str(path or "")), "", ""
        for project in self._by_first.get(given.partition("/")[0], ()):
            whole = nfc(project)
            if given.startswith(whole + "/") and len(whole) > len(best):
                best, inside = project, given[len(whole) + 1 :]
        return best, inside or given

    def file(self, relative, kinds=None, error="That file no longer exists"):
        """A file inside a project -> (its path, the project's folder, its name in there)"""
        path = self.path(relative)
        project, name = self.resolve(relative)
        if not project or not path.is_file() or (kinds and ending(path.name) not in kinds):
            raise Problem(error)
        return path, self.project(project), name

    def check_unused(self, name, besides=None, within=None):
        folder = within or self.root
        if any(nfc(f.name).lower() == name.lower() and f != besides for f in folder.iterdir()):
            raise Problem("There's already a project with that name")

    # ── project.json ──

    def read_notes(self, folder):
        """What's in project.json. If it can't be read, "_bad" says why."""
        file = folder / NOTES
        try:
            stat = file.stat()
        except FileNotFoundError:
            return {"_bad": IN_ICLOUD} if (folder / f".{NOTES}.icloud").exists() else {}
        version = (stat.st_mtime_ns, stat.st_size)
        if file in self.notes and self.notes[file][0] == version:
            return self.notes[file][1]
        try:
            notes = read_dict(file)
        except ValueError:
            notes = {"_bad": MISTYPED}
        except OSError:
            return {"_bad": IN_ICLOUD}
        self.notes[file] = (version, notes)
        return notes

    @contextmanager
    def edit_notes(self, folder):
        """Gives a copy to change, and saves it afterwards."""
        notes = copy.deepcopy(self.read_notes(folder))
        if notes.get("_bad"):
            raise Problem(notes["_bad"])
        yield notes
        write_json(folder / NOTES, notes)
        self.notes.pop(folder / NOTES, None)

    # ── adding files ──

    def add_file(self, source, folder, name):
        """Copies a file in under a name that isn't taken. Returns the name."""
        hidden = folder / f".printshop-{new_id()}"
        try:
            shutil.copyfile(source, hidden)
            return put_in(hidden, folder, name)
        finally:
            hidden.unlink(missing_ok=True)

    # ── listing ──

    def list_files(self):
        """
        {project: [files]}, with "" for files that aren't in one. A project may sit in folders of folders: a
        folder of files is a project, a folder of only folders holds them, and an empty folder is a project
        with nothing in it yet.
        """
        tree = {"": []}
        for entry in sorted(os.scandir(self.root), key=lambda e: e.name.lower()):
            if entry.name[0] == "." or entry.is_symlink():
                continue
            if entry.is_dir():
                self._within(entry, entry.name, 1, tree)
            elif entry.is_file():
                tree[""] += describe_all(self.root, [entry.name])
        # Replaced whole, once the scan worked: requests look projects up in it while a scan is going on
        by_first = {}
        for project in filter(None, tree):
            by_first.setdefault(nfc(project).partition("/")[0], []).append(project)
        self._by_first = by_first
        return tree

    def _within(self, entry, name, depth, tree):
        """Puts one folder in the tree: as a project if it holds files, or as a group of the folders in it."""
        inside = [e for e in sorted(os.scandir(entry.path), key=lambda e: e.name.lower()) if ok_to_read(e)]
        if any(not e.is_dir() for e in inside) or not inside:
            # How deep its files may sit: no path inside 3D Prints has more than WHOLE names
            deepest = min(DEEPEST, WHOLE - depth - 1)
            tree[name] = list(describe_all(entry.path, files_inside(entry.path, deepest)))
        elif depth < WHOLE - 1:  # room below for a project with a file in it
            for child in inside:
                self._within(child, f"{name}/{child.name}", depth + 1, tree)


def ok_to_read(entry):
    return entry.name[0] != "." and not entry.is_symlink()


def read_dict(file):
    value = json.loads(file.read_text())
    if not isinstance(value, dict):
        raise ValueError("Not an object")
    return value


def files_inside(folder, deepest=DEEPEST):
    for base, folders, names in os.walk(folder):
        depth = base[len(folder) :].count(os.sep)
        folders[:] = sorted(
            f for f in folders if depth < deepest and f[0] != "." and not os.path.islink(os.path.join(base, f))
        )
        for name in sorted(names):
            path = os.path.join(base, name)
            if name[0] != "." and not os.path.islink(path):
                yield os.path.relpath(path, folder)


def describe_all(folder, names):
    for name in names:
        base = os.path.basename(name)
        if base in IGNORED or base.endswith(UNFINISHED):
            continue
        stat = os.stat(os.path.join(folder, name))
        extension = ending(base)
        yield {
            "name": name,
            "size": stat.st_size,
            "mtime": stat.st_mtime,
            "kind": "model" if extension in MODELS else "picture" if extension in PICTURES else "file",
            "ext": extension[1:],
            # iCloud keeps a file's size but no disk blocks when it's only online. Reading one from here fails.
            "cloud": stat.st_size > 0 and stat.st_blocks == 0,
        }
