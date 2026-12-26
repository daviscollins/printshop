"""
Models saved to a MakerWorld collection called Ideas become projects with the status "idea".

Each model is added once. Renaming or deleting its project, or taking it out of the collection, changes nothing here.
Its 3MF, the print profile its designer made the default, follows once: slowly, since Bambu blocks addresses that hurry.
"""

import re
import time
import urllib.parse
import urllib.request
import zipfile

from .common import log, new_id, read_json, write_json
from .model_names import nfc
from .saves import LARGEST_FILE

COLLECTION = "ideas"  # its name on MakerWorld, in any mix of capitals
FAVORITES = "/v1/design-service"
PAGE_SIZE, MOST_PAGES = 50, 20
LONG_TITLE, LONGEST_NAME = 40, 70
PICTURE_HOST = ".bblmw.com"  # where MakerWorld keeps its pictures
SMALLER = "x-oss-process=image/resize,w_1200"
LARGEST_PICTURE = 10_000_000
FILE_HOSTS = (".bblmw.com", ".amazonaws.com")
FILES_PER_SYNC, PAUSE = 5, 3  # seconds between files
FIRST_RETRY, LONGEST_RETRY = 3600, 24 * 3600  # seconds, doubling in between
MB = 2**20


class Ideas:
    def __init__(self, folder, projects):
        self.projects = projects
        self.folder = folder
        self.file = folder / "ideas.json"
        # {design id: {name: the project's when it was added, file: whether that's settled, tries, retry: when}}
        self.added = {}

    def sync(self, call):
        """`call(path)` returns Bambu's parsed reply."""
        if not (self.projects.connected and self.projects.ready) or self.projects.error:
            return
        # It used to hold only the names
        added = read_json(self.file, {})
        self.added = {key: a if isinstance(a, dict) else {"name": a} for key, a in added.items()}
        self.add_projects(call)
        self.add_files(call)

    def add_projects(self, call):
        collection = find_collection(call(f"{FAVORITES}/my/favorites/listlite"))
        if not collection:
            return
        known = self.added.keys() | self.linked().keys()
        for design in fetch_designs(call, collection):
            key = str(design["id"])
            if key in known:
                continue
            name = self.projects.add_idea(project_name(design), link_to(design), fetch_picture(design.get("cover")))
            known.add(key)
            self.added[key] = {"name": name}
            write_json(self.file, self.added)
            log("ideas: added", name)

    def add_files(self, call):
        """Gets the 3MF of ideas that don't have one yet. A failure ends the round, and that one waits its turn."""
        fetched = 0
        for key, idea in self.added.items():
            project = self.linked().get(key)
            if idea.get("file") or not project or time.time() < idea.get("retry", 0):
                continue
            if any(f["kind"] == "model" for f in self.projects.tree.get(project, [])):
                idea["file"] = True  # someone was quicker
                write_json(self.file, self.added)
                continue
            if fetched == FILES_PER_SYNC:
                return
            if fetched:
                time.sleep(PAUSE)
            fetched += 1
            try:
                name = self.add_file(call, key, project)
            except Exception as error:
                tries = idea["tries"] = idea.get("tries", 0) + 1
                idea["retry"] = time.time() + min(FIRST_RETRY * 2 ** min(tries - 1, 10), LONGEST_RETRY)
                write_json(self.file, self.added)
                log(f"ideas: no file for {project}:", type(error).__name__, error)
                return
            idea["file"] = True
            idea.pop("tries", None)
            idea.pop("retry", None)
            write_json(self.file, self.added)
            log("ideas: added", name, "to", project)

    def add_file(self, call, key, project):
        design = call(f"{FAVORITES}/design/{int(key)}")
        reply = call(f"{FAVORITES}/instance/{int(design['defaultInstanceId'])}/f3mf?type=download")
        temporary = self.folder / f".idea-{new_id()}"
        try:
            download(reply.get("url"), temporary)
            return self.projects.add_file(temporary, project, file_name(reply.get("name"), project))["name"]
        finally:
            temporary.unlink(missing_ok=True)

    def linked(self):
        """{design id: the project that links to it}. Finds renamed ones, and all of them if ideas.json is lost."""
        found = {}
        for project, notes in list(self.projects.notes.items()):
            link = re.search(r"/models/(\d+)", str(notes.get("link") or ""))
            if link:
                found[link[1]] = project
        return found


def find_collection(reply):
    hits = reply.get("hits") if isinstance(reply, dict) else None
    for hit in hits or []:
        if isinstance(hit, dict) and str(hit.get("title")).strip().lower() == COLLECTION:
            return hit.get("id")
    return None


def fetch_designs(call, collection):
    """Everything in the collection, page by page."""
    designs, offset = {}, 0
    for _ in range(MOST_PAGES):
        reply = call(f"{FAVORITES}/favorites/{int(collection)}/designs?limit={PAGE_SIZE}&offset={offset}")
        hits = (reply.get("hits") if isinstance(reply, dict) else None) or []
        designs |= {h["id"]: h for h in hits if isinstance(h, dict) and isinstance(h.get("id"), int)}
        offset += len(hits)
        if not hits or offset >= (reply.get("total") or 0):
            break
    return list(designs.values())


def project_name(design):
    """The title as a folder name. Long ones usually go on after a comma or a dash, so they're cut there."""
    title = nfc(" ".join(str(design.get("title") or "").split()))
    if len(title) > LONG_TITLE:
        title = re.split(r"(?<=\w{3})(?:, | [-–—|/(] ?)", title, maxsplit=1)[0]
    if len(title) > LONGEST_NAME:
        title = title[:LONGEST_NAME].rsplit(" ", 1)[0]
    name = re.sub(r"\s*[/\\:\x00-\x1f]+\s*", "-", title).strip(" .-")
    return name or f"MakerWorld {design['id']}"


def link_to(design):
    slug = re.sub(r"[^\w-]", "", str(design.get("slug") or ""), flags=re.ASCII)
    return f"https://makerworld.com/en/models/{design['id']}" + (f"-{slug}" if slug else "")


def file_name(name, project):
    """The designer's name for the file, or else the project's."""
    stem = re.sub(r"\.3mf$", "", nfc(str(name or "")).strip(), flags=re.IGNORECASE)
    stem = re.sub(r"\s*[/\\:\x00-\x1f]+\s*", "-", stem).strip(" .-")
    while len(stem.encode()) > 150:
        stem = stem[:-1]
    return (stem or project) + ".3mf"


def download(address, path):
    """The address carries its own signature, so it's used as it is and without the login."""
    parts = urllib.parse.urlsplit(str(address or ""))
    if parts.scheme != "https" or not (parts.hostname or "").endswith(FILE_HOSTS):
        raise ValueError("Bambu gave no link to the file")
    request = urllib.request.Request(address, headers={"User-Agent": "printshop/1.0"})
    size = 0
    with urllib.request.urlopen(request, timeout=60) as response, open(path, "wb") as file:
        while chunk := response.read(MB):
            size += len(chunk)
            if size > LARGEST_FILE:
                raise ValueError("The file is too big")
            file.write(chunk)
    if not zipfile.is_zipfile(path):  # an error page, or cut off
        raise ValueError("What came back isn't a 3MF")


def fetch_picture(address):
    """-> (the picture, its file ending), or None. An idea is still worth having without its picture."""
    try:
        parts = urllib.parse.urlsplit(str(address or ""))
        if parts.scheme != "https" or not (parts.hostname or "").endswith(PICTURE_HOST):
            return None
        smaller = urllib.parse.urlunsplit(parts._replace(query=parts.query or SMALLER))
        request = urllib.request.Request(smaller, headers={"User-Agent": "printshop/1.0"})
        with urllib.request.urlopen(request, timeout=25) as response:
            picture = response.read(LARGEST_PICTURE + 1)
    except (OSError, ValueError) as error:
        log("ideas: no picture:", repr(error))
        return None
    ending = picture_ending(picture)
    return (picture, ending) if ending and len(picture) <= LARGEST_PICTURE else None


def picture_ending(picture):
    if picture.startswith(b"\xff\xd8\xff"):
        return ".jpg"
    if picture.startswith(b"\x89PNG\r\n\x1a\n"):
        return ".png"
    if picture.startswith(b"GIF8"):
        return ".gif"
    return ".webp" if picture[:4] == b"RIFF" and picture[8:12] == b"WEBP" else None
