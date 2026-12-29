"""
Which version this is, and whether there's a newer release on GitHub. See specs/012-in-app-updates/.

GitHub is asked once a day, or when the owner wants to know. It's told nothing about this installation.
"""

import json
import re
import shlex
import threading
import time
import urllib.error
import urllib.request

from .common import load_json, log, read_json, write_json
from .config import INSTALL_DIR, RELEASES_API

RELEASES = "/repos/daviscollins/printshop/releases?per_page=100"
RELEASE_PAGE = "https://github.com/daviscollins/printshop/releases/"
VERSION = re.compile(r"(\d{1,6})\.(\d{1,6})\.(\d{1,6})", re.ASCII)
HOUR, DAY = 3600, 24 * 3600
AT_ONCE = 10  # seconds within which two checks are one
LARGEST_LIST = 10_000_000
LONGEST_NOTES = 50_000


class Unreachable(Exception):
    """GitHub couldn't be asked."""


def number(version):
    """ "1.10.0" as (1, 10, 0), or None if it isn't a version."""
    match = VERSION.fullmatch(version) if isinstance(version, str) else None
    return match and tuple(int(part) for part in match.groups())


def installed_version(page):
    """(version, whether it's exactly that release), from the file that comes with the built page."""
    try:
        saved = read_json(page / "version.json", {})
        if number(saved["version"]):
            return saved["version"], saved.get("release") is True
    except (OSError, ValueError, TypeError, KeyError, AttributeError):
        pass
    return "", False


def published(listed):
    """The releases that count in GitHub's list, newest first."""
    found = {}
    for entry in listed:
        tag = entry.get("tag_name")
        version = tag[1:] if isinstance(tag, str) and tag.startswith("v") else ""
        if number(version) and not entry.get("draft") and not entry.get("prerelease"):
            link = str(entry.get("html_url") or "")
            found[version] = {
                "version": version,
                "date": str(entry.get("published_at") or "")[:10],
                "notes": str(entry.get("body") or "").replace("\r\n", "\n")[:LONGEST_NOTES],
                "url": link if link.startswith(RELEASE_PAGE) else "",
            }
    return sorted(found.values(), key=lambda release: number(release["version"]), reverse=True)


class Updates(threading.Thread):
    """`page` is the folder of the built page, and `daily()` says whether to check every day."""

    def __init__(self, folder, page, daily):
        super().__init__(daemon=True)
        self.file, self.page, self.daily = folder / "updates.json", page, daily
        self.lock = threading.Lock()  # one check at a time
        self.writing = threading.Lock()
        nothing = {"tried": 0, "worked": 0, "failures": 0, "etag": "", "releases": [], "seen": ""}
        self.found = nothing | load_json(self.file, dict)

    def save(self, **changes):
        with self.writing:
            self.found = self.found | changes
            write_json(self.file, self.found)

    # ── checking ──

    def run(self):
        while True:
            if self.is_due():
                try:
                    self.check()
                except Unreachable as error:
                    log("updates: couldn't check:", error)
                except Exception as error:  # a full disk, for example: try again later
                    log("updates:", repr(error))
            time.sleep(60)  # goes by the clock and not one long wait, as the computer may sleep

    def is_due(self):
        if not self.daily():
            return False
        failures = self.found["failures"]
        wait = min(HOUR * 2 ** min(failures - 1, 10), DAY) if failures else DAY
        since = time.time() - self.found["tried"]
        return since < 0 or since >= wait

    def check(self):
        with self.lock:
            now, found = time.time(), self.found
            if 0 <= now - found["tried"] < AT_ONCE:
                if found["failures"]:
                    raise Unreachable("it failed just now")
                return
            try:
                answer = self.ask(found["etag"])
            except (OSError, ValueError, AttributeError) as error:
                self.save(tried=now, failures=found["failures"] + 1)
                raise Unreachable(error) from None
            self.save(tried=now, worked=now, failures=0, **answer)

    def ask(self, etag):
        """What's changed since the answer with that etag."""
        headers = {"Accept": "application/vnd.github+json", "User-Agent": "printshop"}
        if etag:
            headers["If-None-Match"] = etag
        try:
            with urllib.request.urlopen(urllib.request.Request(RELEASES_API + RELEASES, headers=headers), timeout=15) as r:
                listed = json.loads(r.read(LARGEST_LIST))
                if not isinstance(listed, list):
                    raise ValueError("not a list of releases")
                return {"etag": r.headers.get("ETag") or "", "releases": published(listed)}
        except urllib.error.HTTPError as error:
            error.close()
            if error.code == 304:
                return {}
            raise

    # ── for the page ──

    def newer(self):
        version = number(installed_version(self.page)[0])
        return [r for r in self.found["releases"] if version and number(r["version"]) > version]

    def state(self):
        """The part of /api/state that only the owner gets."""
        version, is_release = installed_version(self.page)
        newest = next((r["version"] for r in self.newer()), "")
        return {
            "version": version,
            "release": is_release,
            "newest": newest,
            "notice": bool(newest) and newest != self.found["seen"],
        }

    def view(self):
        version, is_release = installed_version(self.page)
        major = version and number(version)[0]
        newer = [r | {"big": number(r["version"])[0] > major} for r in self.newer()]
        if not is_release:
            install = "not-a-release"
        elif not newer:
            install = "current"
        else:
            install = "big" if newer[0]["big"] else "off"
        go = [f"cd {shlex.quote(INSTALL_DIR)}"] if INSTALL_DIR else []
        return {
            "tried": self.found["tried"],
            "worked": self.found["worked"],
            "releases": newer,
            "install": install,
            "commands": [*go, "git pull", "./setup.sh"] if is_release else [],
        }

    def see(self, body):
        """The owner has looked at this release, so the notice can go."""
        version = body.get("version")
        if version not in [r["version"] for r in self.found["releases"]]:
            raise ValueError("There's no such release")
        self.save(seen=version)
