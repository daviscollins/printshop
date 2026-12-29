"""Puts together what the page shows about projects, and the smaller version guests get."""

import os
import re

from . import threemf
from .model_names import group, nfc, version_label
from .print_log import match_file
from .printers import FIRST_ID
from .project_folder import file_notes, is_video, join_path

LATEST_PRINTS = 12
SIMILAR_COLOR = 75  # how far apart two colors can be, in RGB, and still count as the same filament
RESULTS = ("good", "ok", "failed")


def build(projects, spools):
    """Call with the projects' lock held."""
    return ProjectView(projects, spools).build()


class ProjectView:
    def __init__(self, projects, spools):
        self.projects, self.spools = projects, spools
        self.tree, self.saves = projects.tree, projects.saves
        self.models = [
            (path, f, self.model_info(path))
            for project, files in self.tree.items()
            for f in files
            if f["kind"] == "model" and (path := join_path(project, f["name"]))
        ]
        self.paths = {path for path, _, _ in self.models}
        self.prints_of, self.unknown_prints = self.sort_prints()

    def build(self):
        removed = self.removed_files()
        return {
            "on": True,
            "ready": self.projects.ready,
            "rev": self.projects.rev,
            "error": self.projects.error,
            "projects": [self.project(p) | {"removed": removed.get(p, [])} for p in self.tree if p],
            "loose": [self.file("", f, {}) for f in self.tree.get("", [])],
            "prints": self.unknown_prints[-LATEST_PRINTS:][::-1],
            "cloud": sum(f["cloud"] for files in self.tree.values() for f in files),
        }

    def model_info(self, path):
        """What was read from a file when it was copied."""
        return self.saves.models.get(self.saves.latest(path), {})

    def sort_prints(self):
        """-> ({path: its prints}, the prints that don't belong to any file)"""
        by_file, unknown = {}, []
        for entry in self.projects.prints.copy():
            path = self.file_of(entry, entry["name"], entry["started"])
            shown = {k: entry.get(k) for k in ("id", "name", "started", "ended", "result", "used")}
            shown["printer"] = entry.get("printer") or FIRST_ID
            shown["won"] = bool(entry.get("wins"))  # a nearly empty spool made it through
            if path:
                by_file.setdefault(path, []).append(shown)
            elif "file" not in entry:
                unknown.append(shown)
        return by_file, unknown

    def file_of(self, entry, name, started):
        """Which of the files here a print was: the one chosen by hand on the page, or else by its name."""
        path = entry["file"] if "file" in entry else match_file(name, started, self.models)
        return path if path in self.paths else None

    def removed_files(self):
        """{project: files that are gone but have a saved copy}"""
        there = {join_path(project, f["name"]) for project, files in self.tree.items() for f in files}
        removed = {}
        for path, saves in self.saves.history.items():
            project, _, name = path.partition("/")
            if path not in there and saves and name and project in self.tree:
                latest = saves[-1]
                removed.setdefault(project, []).append({"name": name, "sha": latest["sha"], "mtime": latest["mtime"]})
        return removed

    def file(self, project, file, notes):
        path = join_path(project, file["name"])
        saves = self.saves.history.get(path) or []
        sha, info = self.saves.latest(path), self.model_info(path)
        about = notes.get(nfc(file["name"])) or {}
        settings = info.get("settings", {})
        favorites = self.projects.favorites
        return file | {
            "path": path,
            "sha": sha,
            "thumb": bool(info.get("thumb")),
            "plates": info.get("plates", 0),
            "names": info.get("names", []),
            "meta": info.get("meta", {}),
            "settings": {k: settings[k] for k in ("layer_height", "printer_model") if settings.get(k)},
            "filaments": [f | find_stock(f, self.spools) for f in info.get("filaments", [])],
            "saves": [{k: s[k] for k in ("sha", "mtime", "size")} for s in reversed(saves[:-1])],
            "note": str(about.get("note") or ""),
            "result": about.get("result") if about.get("result") in RESULTS else "",
            "by": str(about.get("by") or "")[:40],
            "part": str(about.get("part") or ""),
            "pinned": bool(about.get("current")),
            "drawer": bool(about.get("drawer")),
            # A loose file that was moved in Finder is found again by its contents
            "favorite": bool(about.get("favorite"))
            or (not project and nfc(file["name"]) in favorites)
            or (sha is not None and sha in favorites.values()),
            "prints": self.prints_of.get(path, [])[::-1],
        }

    def project(self, name):
        folder = self.projects.folder
        notes = folder.read_notes(folder.root / name)
        about = file_notes(notes)
        files = [self.file(name, f, about) for f in self.tree[name]]
        for f in files:
            if f["kind"] == "picture" or (f["kind"] == "file" and is_video(f["name"])):
                f["shot"] = self.projects.pictures.describe(f["path"], f["mtime"], f["size"])
        models = [f for f in files if f["kind"] == "model"]
        pictures = [f for f in files if f["kind"] == "picture"]
        parts = self.parts(models)
        cover = choose_cover(models, parts)
        chosen = nfc(str(notes.get("photo") or ""))
        prints = [p for f in models for p in f["prints"]]
        return {
            "id": name,
            "status": notes.get("status") if notes.get("status") in ("idea", "done", "paused") else "active",
            "notes": str(notes.get("notes") or ""),
            "link": web_link(notes.get("link")),
            "bad": notes.get("_bad", ""),
            "secret": bool(notes.get("secret")),
            "favorite": bool(notes.get("favorite")),
            "parts": parts,
            "files": [f for f in files if f["kind"] != "model"],
            "cover": cover and cover["sha"],
            "photo": next((f["shot"] for f in pictures if nfc(f["name"]) == chosen), None),
            "picture": pictures[0]["path"] if pictures and not cover else None,
            "mtime": max((f["mtime"] for f in files), default=0),
            "count": len(models),
            "printing": any(not p["ended"] for p in prints),
            "won": any(p["won"] for p in prints),
            "printed": max((p["ended"] or 0 for p in prints if p["result"] == "finished"), default=0),
        }

    def parts(self, models):
        """Groups files that are versions of the same part, newest first."""
        groups = group([os.path.basename(f["name"]) for f in models])
        by_part = {}
        for f in models:
            name = os.path.basename(f["name"])
            f["part"] = f["part"] or groups[name]
            f["label"] = version_label(name, f["part"])
            by_part.setdefault(f["part"].lower(), []).append(f)
        parts = []
        for versions in by_part.values():
            versions.sort(key=lambda f: f["mtime"])
            current = choose_current(versions)
            before = {}
            for f in versions:
                info = self.model_info(f["path"])
                f["changes"] = threemf.changes(before, info) if before and info else []
                f["current"] = f is current
                before = info
            newest = versions[-1]
            parts.append({"name": newest["part"], "versions": versions[::-1], "mtime": newest["mtime"]})
        return sorted(parts, key=lambda p: -p["mtime"])


def web_link(link):
    """project.json can be edited by hand, so only a real web address gets to the page."""
    return link if isinstance(link, str) and re.match(r"https?://", link) else ""


def choose_current(versions):
    """The version to print: the one that's pinned, or else the newest that didn't fail."""
    newest_first = versions[::-1]
    pinned = [f for f in newest_first if f["pinned"]]
    worked = [f for f in newest_first if f["result"] != "failed"]
    return (pinned or worked or newest_first)[0]


def choose_cover(models, parts):
    """The model whose picture shows inside the drawer: the chosen one, or else the newest current one."""
    versions = [f for p in parts for f in p["versions"]]
    chosen = [f for f in models if f["drawer"]]
    current = [f for f in versions if f["current"]]
    return next((f for f in chosen + current + versions if f["thumb"]), None)


def find_stock(filament, spools):
    """Is there filament for this in the library? The same material, in the closest color."""
    if not re.fullmatch(r"#[0-9A-F]{6}", filament["hex"]):
        return {}
    matches = []
    for spool in spools:
        if spool["state"] == "finished" or not spool["hex"]:
            continue
        if spool["line"].lower() != filament["line"].lower():
            continue
        distance = color_distance(filament["hex"], spool["hex"][0])
        if distance <= SIMILAR_COLOR:
            # Here before on its way, then close colors, then loaded ones, then the fullest
            rank = (
                spool["state"] == "ordered",
                round(distance / 12),
                not spool.get("loaded"),
                -spool["left"],
            )
            matches.append((rank, spool))
    if not matches:
        return {"have": None}
    best = min(matches, key=lambda match: match[0])[1]
    same = [
        s
        for s in spools
        if (s["line"], s["color"]) == (best["line"], best["color"]) and s["state"] not in ("finished", "ordered")
    ]
    return {
        "have": {
            "id": best["id"],
            "color": best["color"] or best["line"],
            "hex": best["hex"],
            "left": sum(s["left"] for s in same),
            "loaded": best.get("loaded", ""),
            "ordered": best["state"] == "ordered",
        }
    }


def color_distance(a, b):
    channels = [(int(a[i : i + 2], 16), int(b[i : i + 2], 16)) for i in (1, 3, 5)]
    return sum((x - y) ** 2 for x, y in channels) ** 0.5


# ── guests ──


def for_guests(view):
    """Leaves out secret projects, and any whose settings can't be read, since those might be secret."""
    if not view["on"]:
        return view
    shown = [p | {"removed": []} for p in view["projects"] if not p["secret"] and not p["bad"]]
    return view | {"projects": shown, "prints": [], "error": "", "cloud": 0}


class GuestFiles:
    """What a guest may open: only what's on their page."""

    def __init__(self, guest_view):
        files = list(guest_view.get("loose", []))
        for project in guest_view.get("projects", []):
            files += project["files"]
            files += [f for part in project["parts"] for f in part["versions"]]
        self.paths = {nfc(f["path"]) for f in files}
        self.keys = {f["sha"] for f in files if f["sha"]}  # models and their pictures
        self.keys |= {s["sha"] for f in files for s in f["saves"]}
        self.keys |= {f["shot"]["key"] for f in files if f.get("shot")}
        self.running_prints = {p["name"] for f in files for p in f["prints"] if not p["ended"]}
