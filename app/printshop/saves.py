"""
Copies of every save of every model file, in data/saves, so saving over a file never loses the old one.
Each copy is named after its contents. Also keeps what was read from each 3MF, and its picture.
"""

import hashlib
import os
import time

from . import threemf
from .common import log, new_id, read_json, write_json

LARGEST_FILE = 300 * 2**20
LARGEST_STORE = 2 * 2**30
SAVES_PER_FILE = 15
STILL_SAVING = 8  # a file that changed this many seconds ago may not be complete


class SaveStore:
    def __init__(self, folder, lock):
        self.lock = lock
        self.saves, self.thumbs = folder / "saves", folder / "thumbs"
        self.index_file, self.models_file = folder / "saves.json", folder / "models.json"
        self.history = (load(self.index_file) or {}).get("files", {})  # path: [{sha, size, mtime, at}], newest last
        self.models = load(self.models_file) or {}  # sha: what threemf.read() found

    def write(self):
        write_json(self.index_file, {"files": self.history})
        write_json(self.models_file, self.models)

    def latest(self, path):
        """The sha of a file as it is now, or None if it hasn't been copied."""
        saves = self.history.get(path)
        return saves[-1]["sha"] if saves else None

    def has(self, path, sha):
        return (self.saves / sha).exists() and any(s["sha"] == sha for s in self.history.get(path, []))

    def update(self, root, files, on_rename):
        """Copies what's new or changed. `files` is {path: file}. Returns whether there was anything."""
        changed = False
        for path, file in files.items():
            if not self.needs_copy(path, file):
                continue
            try:
                sha = self.copy(root / path, file)
            except OSError as error:
                file["cloud"] = file["cloud"] or error.errno in (
                    11,
                    35,
                )  # "resource deadlock avoided": in iCloud
                continue
            if sha:
                with self.lock:
                    self.record(path, sha, file, files, on_rename)
                changed = True
        return changed

    def needs_copy(self, path, file):
        if file["kind"] != "model" or file["cloud"] or not 0 < file["size"] <= LARGEST_FILE:
            return False
        saves = self.history.get(path)
        if not saves:
            return True
        if saves[-1]["mtime"] == file["mtime"] and saves[-1]["size"] == file["size"]:
            return False
        return time.time() - file["mtime"] >= STILL_SAVING

    def record(self, path, sha, file, files, on_rename):
        if path not in self.history:
            old = next((p for p, s in self.history.items() if p not in files and s and s[-1]["sha"] == sha), None)
            self.history[path] = self.history.pop(old, [])  # renamed or moved: its history comes along
            if old:
                on_rename(old, path)
        saves = self.history[path]
        if saves and saves[-1]["sha"] == sha:
            saves[-1].update(size=file["size"], mtime=file["mtime"])
        else:
            saves.append({"sha": sha, "size": file["size"], "mtime": file["mtime"], "at": time.time()})

    def copy(self, path, file):
        """Returns the copy's name, or None if the file changed meanwhile. The next round gets it then."""
        self.saves.mkdir(exist_ok=True)
        temporary = self.saves / f".{new_id()}.tmp"
        contents = hashlib.sha256()
        try:
            with open(path, "rb") as source, open(temporary, "wb") as copy:
                while chunk := source.read(2**20):
                    contents.update(chunk)
                    copy.write(chunk)
            stat = path.stat()
            if (stat.st_mtime, stat.st_size) != (file["mtime"], file["size"]):
                return None
            sha = contents.hexdigest()[:32]
            os.replace(temporary, self.saves / sha)
        finally:
            temporary.unlink(missing_ok=True)
        if sha not in self.models:
            self.models[sha] = self.read_model(sha, path.name) if file["ext"] == "3mf" else {}
        return sha

    def read_model(self, sha, name):
        try:
            info = threemf.read(self.saves / sha)
        except Exception as error:  # it can hold anything
            log("3mf:", name, repr(error))
            return {"bad": True}
        picture = info.pop("thumb")
        if picture:
            self.write_thumb(sha, picture)
            info["thumb"] = True
        return info

    def write_thumb(self, sha, picture):
        self.thumbs.mkdir(exist_ok=True)
        temporary = self.thumbs / f".{sha}.tmp"
        temporary.write_bytes(picture)
        temporary.replace(self.thumbs / f"{sha}.png")

    def add_drawn_thumb(self, sha, picture):
        """Keeps the picture the browser drew of a model that came without one. Returns whether it was needed."""
        if sha not in self.models or not any(s and s[-1]["sha"] == sha for s in self.history.values()):
            raise ValueError("Unknown model")
        if self.models[sha].get("thumb"):
            return False
        self.write_thumb(sha, picture)
        self.models[sha] |= {"thumb": True, "drawn": True}
        write_json(self.models_file, self.models)
        return True

    def rename_project(self, old, new):
        self.history = {
            new + path.removeprefix(old) if path.startswith(old + "/") else path: saves
            for path, saves in self.history.items()
        }
        self.write()

    # ── making room ──

    def prune(self):
        """Keeps the newest copies of each file. If that's still too much, the oldest go, but never a file's latest."""
        with self.lock:
            for saves in self.history.values():
                del saves[:-SAVES_PER_FILE]
            self.drop_oldest()
            kept = {s["sha"] for saves in self.history.values() for s in saves}
            for file in [*self.saves.glob("*"), *self.thumbs.glob("*.png")]:
                if file.name[0] != "." and file.stem not in kept:
                    file.unlink()
            self.models = {sha: info for sha, info in self.models.items() if sha in kept}

    def drop_oldest(self):
        sizes = {f.name: f.stat().st_size for f in self.saves.glob("*") if f.name[0] != "."}
        total = sum(sizes.values())
        latest = {saves[-1]["sha"] for saves in self.history.values() if saves}
        older = [(s["at"], s["sha"], path) for path, saves in self.history.items() for s in saves[:-1]]
        for _, sha, path in sorted(older):
            if total <= LARGEST_STORE:
                return
            saves = self.history[path]
            self.history[path] = [s for s in saves if s["sha"] != sha or s is saves[-1]]
            if sha not in latest and sha in sizes:
                (self.saves / sha).unlink()
                total -= sizes.pop(sha)


def load(file):
    try:
        return read_json(file)
    except ValueError:
        return None
