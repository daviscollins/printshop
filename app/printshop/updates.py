"""
Which version this is, and whether there's a newer release on GitHub. See specs/012-in-app-updates/.

GitHub is asked once a day, or when the owner wants to know. It's told nothing about this installation.

Nothing is installed from here: this container can't change its own files. It leaves a request in a folder, and update.sh
on the computer looks the release up by itself, installs it, and says how that's going in another folder.
"""

import json
import re
import shlex
import threading
import time
import urllib.error
import urllib.request

from .common import load_json, log, new_id, read_json, write_json
from .config import INSTALL_DIR, RELEASES_API, UPDATES_ON

RELEASES = "/repos/daviscollins/printshop/releases?per_page=100"
RELEASE_PAGE = "https://github.com/daviscollins/printshop/releases/"
VERSION = re.compile(r"(\d{1,6})\.(\d{1,6})\.(\d{1,6})", re.ASCII)
HOUR, DAY = 3600, 24 * 3600
AT_ONCE = 10  # seconds within which two checks are one
LARGEST_LIST = 10_000_000
LONGEST_NOTES = 50_000
ANSWER_WITHIN = 10  # seconds for update.sh to take a request
RUNNING = ("checking", "downloading", "preparing", "switching", "starting", "going-back")
ENDED = ("installed", "refused", "failed", "put-back", "stuck")
LONGEST_STEP = HOUR  # it gives up on every step long before that
CODE = re.compile(r"[a-z-]{0,40}", re.ASCII)


class Unreachable(Exception):
    """GitHub couldn't be asked."""


class CantInstall(Exception):
    """Not this version, or not now."""


class NoHelper(Exception):
    """update.sh didn't answer."""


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


def is_big(version, installed):
    """Its first number went up, so it needs something from the owner."""
    return number(version)[0] > number(installed)[0]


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
    """
    `page` is the folder of the built page, and `daily()` says whether to check every day. `helper` is the folder it
    shares with update.sh.
    """

    def __init__(self, folder, page, daily, helper):
        super().__init__(daemon=True)
        self.file, self.page, self.daily = folder / "updates.json", page, daily
        self.request, self.status = helper / "ask/request", helper / "status/update.json"
        self.asking = threading.Lock()  # one update at a time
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

    # ── installing ──

    def progress(self):
        """What update.sh last said, or None. It may be from an older or a newer one than this server."""
        try:
            said = read_json(self.status, {})
            step, at = said["step"], said["at"]
            known = step in RUNNING + ENDED and isinstance(at, int) and CODE.fullmatch(said["reason"])
            if not known or not re.fullmatch(r"[0-9a-f]{8}", said["id"]) or not number(said["to"]):
                return None
            progress = {key: said[key] for key in ("id", "to", "step", "reason", "at")}
            progress["from"] = said["from"] if number(said["from"]) else ""
        except (OSError, ValueError, TypeError, KeyError):
            return None
        if step in RUNNING and time.time() - at > LONGEST_STEP:
            progress |= {"step": "failed", "reason": "cut-off"}
        return progress

    def is_running(self):
        progress = self.progress()
        return bool(progress) and progress["step"] in RUNNING

    def install(self, body):
        """Asks update.sh for the newest release, and waits until it has started on it."""
        if not self.asking.acquire(blocking=False):
            raise CantInstall("An update is already being installed")
        try:
            can = self.can_install()
            if can == "running":
                raise CantInstall("An update is already being installed")
            if can != "yes":
                raise CantInstall("This can't be installed from the page")
            if body.get("version") != self.newer()[0]["version"]:
                raise CantInstall("There's a newer release by now. Close this and open it again.")
            return {"id": self.hand_over(body["version"])}
        finally:
            self.asking.release()

    def hand_over(self, version):
        asked = new_id()
        try:
            temporary = self.request.with_name(f".{asked}")
            temporary.write_text(f"{asked}\n{version}\n")
            temporary.replace(self.request)
        except OSError as error:
            raise NoHelper(error) from None
        if self.answered(asked):
            return asked
        try:
            self.request.unlink()  # so it isn't installed later, when nobody expects it
        except FileNotFoundError:  # it was only just taken
            if self.answered(asked):
                return asked
        raise NoHelper

    def answered(self, asked):
        end = time.monotonic() + ANSWER_WITHIN
        while time.monotonic() < end:
            progress = self.progress()
            if progress and progress["id"] == asked:
                return True
            time.sleep(0.2)
        return False

    def can_install(self):
        """ "yes", or why not."""
        version, is_release = installed_version(self.page)
        newer = self.newer()
        if self.is_running():
            return "running"
        if not is_release:
            return "not-a-release"
        if not newer:
            return "current"
        if is_big(newer[0]["version"], version):
            return "big"
        return "yes" if UPDATES_ON else "off"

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
            "progress": self.progress(),
        }

    def view(self):
        version, is_release = installed_version(self.page)
        newer = [r | {"big": is_big(r["version"], version)} for r in self.newer()]
        go = [f"cd {shlex.quote(INSTALL_DIR)}"] if INSTALL_DIR else []
        return {
            "tried": self.found["tried"],
            "worked": self.found["worked"],
            "releases": newer,
            "install": self.can_install(),
            "commands": [*go, "git pull", "./setup.sh"] if is_release else [],
        }

    def see(self, body):
        """The owner has looked at this release, so the notice can go."""
        version = body.get("version")
        if version not in [r["version"] for r in self.found["releases"]]:
            raise ValueError("There's no such release")
        self.save(seen=version)
