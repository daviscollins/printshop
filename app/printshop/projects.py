"""
Projects: watches the "3D Prints" folder, and makes the changes the page asks for.

The files are the truth. project_folder.py reads them, saves.py keeps copies as they change, print_log.py
remembers what was printed, and project_view.py puts it all together for the page.
"""

import base64
import os
import re
import threading
import time

from . import project_view
from .common import load_json, log, today, write_json
from .model_names import nfc
from .pictures import SmallPictures
from .print_log import PrintLog
from .project_folder import (
    MODELS,
    NOTES,
    PICTURES,
    VIDEOS,
    Problem,
    ProjectFolder,
    check_name,
    file_notes,
    free_name,
    is_video,
    join_path,
    put_in,
    set_file_note,
    split_path,
)
from .saves import SaveStore

SCAN_EVERY = 15  # seconds
STATUSES = ("idea", "active", "done", "paused")
RESULTS = ("", "good", "ok", "failed")

BLOCKED = (
    "macOS is blocking access to the folder. On the Mac running printshop, open System Settings > Privacy & Security > "
    "Files & Folders and turn on iCloud Drive for OrbStack."
)
GONE = "The 3D Prints folder can't be found in iCloud Drive."


class Projects(threading.Thread):
    """`root` is None when there's no folder to watch."""

    def __init__(self, root, data):
        super().__init__(daemon=True)
        self.connected = bool(root)
        self._folder = ProjectFolder(root) if root else None
        self.lock = threading.RLock()
        self.scanning = threading.Lock()  # one scan at a time. Taken before `lock`, never while holding it
        self.saves = SaveStore(data, self.lock)
        self.prints = PrintLog(data, self.lock, self.changed)
        self.pictures = SmallPictures(data)
        # Favorites outside any project, as {name: sha}. The rest are in project.json.
        self.favorites_file = data / "favorites.json"
        self.favorites = load_json(self.favorites_file, dict)
        self.tree = {}  # {project: [files]}, from the last scan
        self.notes = {}  # {project: project.json}, from the last scan
        self.rev = 1  # goes up whenever the page would look different
        self.error, self.ready = "", False
        self.asked = threading.Event()

    @property
    def folder(self):
        if not self._folder:
            raise Problem("The 3D Prints folder isn't connected")
        return self._folder

    def changed(self):
        self.rev += 1

    # ── watching the folder ──

    def run(self):
        while self.connected:
            try:
                self.scan()
                self.error = ""
            except PermissionError:
                self.error = BLOCKED
            except FileNotFoundError:
                self.error = GONE
            except Exception as error:
                log("projects:", repr(error))
                self.error = f"Couldn't read the 3D Prints folder ({type(error).__name__})"
            self.ready = True
            self.asked.wait(SCAN_EVERY)
            self.asked.clear()

    def scan(self):
        with self.scanning:
            self.read_folder()

    def read_folder(self):
        tree = self.folder.list_files()
        files = {join_path(project, f["name"]): f for project, inside in tree.items() for f in inside}
        copied = self.saves.update(self.folder.root, files, self.carry_notes)
        if copied:
            self.saves.prune()
            self.prune_pictures(files)
            with self.lock:
                self.saves.write()
        notes = {project: self.folder.read_notes(self.folder.root / project) for project in tree if project}
        with self.lock:
            if copied or tree != self.tree or notes != self.notes:
                self.tree, self.notes = tree, notes
                self.changed()

    def scan_now(self):
        """After a change from the page, so its next request shows it."""
        try:
            self.scan()
        except OSError:
            self.asked.set()  # run() finds out what's wrong

    def carry_notes(self, old_path, new_path):
        """A renamed or moved file keeps what's written about it."""
        (old_project, old_name), (new_project, new_name) = split_path(old_path), split_path(new_path)
        old_folder, new_folder = self.folder.root / old_project, self.folder.root / new_project
        if not old_project or not new_project or not old_folder.is_dir():
            return
        about = file_notes(self.folder.read_notes(old_folder)).get(nfc(old_name))
        there = self.folder.read_notes(new_folder)
        if not about or there.get("_bad") or nfc(new_name) in file_notes(there):
            return
        with self.folder.edit_notes(new_folder) as notes:
            set_file_note(notes, new_name, **about)
            if old_project == new_project:
                notes["files"].pop(nfc(old_name), None)

    def prune_pictures(self, files):
        if self.ready:
            shown = {p: f for p, f in files.items() if f["kind"] == "picture" or is_video(f["name"])}
            self.pictures.prune({self.pictures.describe(p, f["mtime"], f["size"])["key"] for p, f in shown.items()})

    # ── what the page shows ──

    def view(self, spools):
        if not self.connected:
            return {"on": False, "rev": self.rev}
        with self.lock:
            return project_view.build(self, spools)

    def files_of(self, prints):
        """{print's key: the file it was}, for what usage.join() returns."""
        if not self.connected:
            return {}
        with self.lock:
            view = project_view.ProjectView(self, [])
            return {p["key"]: path for p in prints if (path := view.file_of(p["entry"] or p, p["name"], p["at"]))}

    def guest_view(self, spools):
        return project_view.for_guests(self.view(spools))

    def guest_files(self, spools):
        return project_view.GuestFiles(self.guest_view(spools))

    # ── changes to a project ──

    def create(self, body):
        name = check_name(body.get("name"))
        with self.lock:
            self.folder.check_unused(name)
            folder = self.folder.root / name
            folder.mkdir()
            write_json(folder / NOTES, {"status": "idea", "created": today()})
        self.scan_now()
        return {"id": name}

    def add_idea(self, name, link, picture=None):
        """Starts a project for a model from MakerWorld. `picture` is (contents, file ending). Returns its name."""
        with self.lock:
            name = free_name(self.folder.root, check_name(name))
            folder = self.folder.root / name
            folder.mkdir()
            write_json(folder / NOTES, {"status": "idea", "created": today(), "link": link})
            if picture:
                contents, extension = picture
                hidden = folder / ".makerworld.tmp"
                hidden.write_bytes(contents)
                hidden.rename(folder / f"makerworld{extension}")
        self.scan_now()
        return name

    def edit(self, body):
        """Changes a project's status, notes or secrecy, and its name last, since that changes its path."""
        with self.lock:
            folder = self.folder.project(body.get("project"))
            if body.keys() & {"status", "notes", "secret"}:
                with self.folder.edit_notes(folder) as notes:
                    if body.get("status") in STATUSES:
                        notes["status"] = body["status"]
                    if "notes" in body:
                        notes["notes"] = str(body["notes"] or "")[:20000]
                    if "secret" in body:
                        set_mark(notes, "secret", body["secret"])
            name = folder.name
            if body.get("name") and nfc(body["name"]).strip() != nfc(name):
                name = check_name(body["name"])
                self.rename(folder, name)
        self.scan_now()
        return {"id": name}

    def rename(self, folder, name):
        self.folder.check_unused(name, besides=folder)
        folder.rename(self.folder.root / name)
        self.saves.rename_project(folder.name, name)
        self.prints.rename_project(folder.name, name)

    def set_photo(self, body):
        """Chooses the project's main picture: `file` is its name inside the project, or "" for none."""
        with self.lock:
            folder = self.folder.project(body.get("project"))
            name = nfc(str(body.get("file") or ""))
            if name:
                self.folder.file(f"{folder.name}/{name}", PICTURES, "Choose a picture that's in this project")
            with self.folder.edit_notes(folder) as notes:
                notes.pop("photo", None)
                if name:
                    notes["photo"] = name
        self.scan_now()

    def set_favorite(self, body):
        """Marks a project, a file in one, or a loose file as a favorite, or takes the mark off."""
        on, path = bool(body.get("on")), str(body.get("path") or "")
        with self.lock:
            if not path:
                with self.folder.edit_notes(self.folder.project(body.get("project"))) as notes:
                    set_mark(notes, "favorite", on)
            else:
                self.set_file_favorite(path, on)
            self.changed()
        self.scan_now()

    def set_file_favorite(self, path, on):
        if not self.folder.path(path).is_file():
            raise Problem("That file no longer exists")
        project, name = split_path(path)
        sha = self.saves.latest(path)
        # A loose file's mark follows it into a project, so taking it off means looking here for both
        loose = {n: s for n, s in self.favorites.items() if s != sha and (project or n != nfc(path))}
        if project:
            with self.folder.edit_notes(self.folder.project(project)) as notes:
                set_file_note(notes, name, favorite=on)
        elif on:
            loose[nfc(path)] = sha
        self.save_favorites(loose)

    def save_favorites(self, favorites):
        if favorites != self.favorites:
            self.favorites = favorites
            write_json(self.favorites_file, favorites)

    # ── changes to a file ──

    def edit_file(self, body):
        """Changes what's written about a file, never the file itself."""
        fields = {}
        if "note" in body:
            fields["note"] = str(body["note"] or "")[:5000]
        if body.get("result") in RESULTS:
            fields["result"] = body["result"]
        if "part" in body:
            fields["part"] = str(body["part"] or "").strip()[:80]
        if "current" in body:
            fields["current"] = bool(body["current"])
        with self.lock:
            _, folder, name = self.folder.file(body.get("path"))
            with self.folder.edit_notes(folder) as notes:
                if "current" in body:  # only one version of a part is pinned
                    for sibling in body.get("siblings") or []:
                        set_file_note(notes, str(sibling), current=False)
                set_file_note(notes, name, **fields)
        self.scan_now()

    def set_drawer_model(self, body):
        """Chooses the model that shows inside a project's drawer. It's a file's note, so it survives a rename."""
        with self.lock:
            _, folder, name = self.folder.file(body.get("path"), MODELS, "Choose a model that's in a project")
            with self.folder.edit_notes(folder) as notes:
                for other in file_notes(notes):
                    set_file_note(notes, other, drawer=False)
                set_file_note(notes, name, drawer=bool(body.get("on", True)))
        self.scan_now()

    def move(self, body):
        """Moves a file into another project."""
        file, folder = self.folder.path(body.get("path")), self.folder.project(body.get("project"))
        if not file.is_file():
            raise Problem("That file no longer exists")
        with self.lock:
            name = put_in(file, folder, file.name)
            old_name = nfc(file.name)
            was_favorite = file.parent == self.folder.root and old_name in self.favorites
            if was_favorite and not self.folder.read_notes(folder).get("_bad"):
                with self.folder.edit_notes(folder) as notes:
                    set_file_note(notes, name, favorite=True)
                self.save_favorites({n: sha for n, sha in self.favorites.items() if n != old_name})
        self.scan_now()
        return {"id": folder.name}

    def add_file(self, source, project, name):
        """Copies a file into a project, under a name that isn't taken."""
        folder, name = self.folder.project(project), check_name(name)
        with self.lock:
            name = self.folder.add_file(source, folder, name)
        self.scan_now()
        return {"name": name}

    def restore(self, body):
        """Puts a saved copy back: under its old name if that file is gone, or else as a new file beside it."""
        sha, path = str(body.get("sha") or ""), str(body.get("path") or "")
        project, name = split_path(path)
        if not project or not re.fullmatch(r"[0-9a-f]{32}", sha) or not self.saves.has(path, sha):
            raise Problem("That saved copy is gone")
        name = os.path.basename(name)
        if (self.folder.root / path).exists():
            saved = next(s["mtime"] for s in self.saves.history[path] if s["sha"] == sha)
            stem, extension = os.path.splitext(name)
            when = time.strftime("%b %-d %-I.%M %p", time.localtime(saved))
            name = f"{stem} (from {when}){extension}"
        return self.add_file(self.saves.saves / sha, project, name)

    def assign_print(self, body):
        """Says which file a print in the log was. No path means none of them."""
        path = body.get("path") or ""
        if path:
            self.folder.path(path)
        self.prints.assign(body.get("id"), path)

    # ── pictures the browser made ──

    def save_small_picture(self, body):
        """Keeps the small copy of a project's picture, or the still from its video."""
        jpeg = base64.b64decode(str(body.get("small") or ""), validate=True)
        file, _, _ = self.folder.file(body.get("path"), PICTURES | VIDEOS, "Choose a picture that's in a project")
        stat = file.stat()
        self.pictures.save(self.pictures.describe(body["path"], stat.st_mtime, stat.st_size)["key"], jpeg)
        with self.lock:
            self.changed()

    def save_preview(self, body):
        """Keeps the picture the browser drew of a model that came without one."""
        png = base64.b64decode(str(body.get("png") or ""), validate=True)
        if not png.startswith(b"\x89PNG\r\n\x1a\n") or not 200 < len(png) < 450_000:
            raise Problem("That preview couldn't be read")
        with self.lock:
            if self.saves.add_drawn_thumb(str(body.get("sha") or ""), png):
                self.changed()


def set_mark(notes, field, on):
    """Marks are left out when they're off, so project.json stays short."""
    notes.pop(field, None)
    if on:
        notes[field] = True
