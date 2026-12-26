"""
Models saved to a MakerWorld collection called Ideas become projects with the status "idea".

Each model is added once. Renaming or deleting its project, or taking it out of the collection, changes nothing here.
"""

import re
import urllib.parse
import urllib.request

from .common import log, read_json, today, write_json
from .model_names import nfc

COLLECTION = "ideas"  # its name on MakerWorld, in any mix of capitals
FAVORITES = "/v1/design-service"
PAGE_SIZE, MOST_PAGES = 50, 20
LONG_TITLE, LONGEST_NAME = 40, 70
PICTURE_HOST = ".bblmw.com"  # where MakerWorld keeps its pictures
SMALLER = "x-oss-process=image/resize,w_1200"
LARGEST_PICTURE = 10_000_000


class Ideas:
    def __init__(self, folder, projects):
        self.projects = projects
        self.file = folder / "ideas.json"  # {design id: the project's name when it was added}

    def sync(self, call):
        """`call(path)` returns Bambu's parsed reply."""
        if not (self.projects.connected and self.projects.ready) or self.projects.error:
            return
        collection = find_collection(call(f"{FAVORITES}/my/favorites/listlite"))
        if not collection:
            return
        added = read_json(self.file, {})
        known = added.keys() | self.linked()
        for design in fetch_designs(call, collection):
            key = str(design["id"])
            if key in known:
                continue
            name = self.projects.add_idea(project_name(design), link_to(design), fetch_picture(design.get("cover")))
            known.add(key)
            added[key] = name
            write_json(self.file, added)
            log("ideas: added", name)

    def linked(self):
        """The designs that projects already link to, in case ideas.json is lost."""
        links = (re.search(r"/models/(\d+)", str(n.get("link") or "")) for n in list(self.projects.notes.values()))
        return {link[1] for link in links if link}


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
