import json
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer
from unittest import mock

import support
from printshop import updates
from printshop.updates import DAY, HOUR, Unreachable, Updates, installed_version

NOW = 1_800_000_000


def release(version, notes="Notes", **fields):
    return {
        "tag_name": f"v{version}",
        "draft": False,
        "prerelease": False,
        "published_at": "2027-01-04T10:00:00Z",
        "body": notes,
        "html_url": f"https://github.com/daviscollins/printshop/releases/tag/v{version}",
    } | fields


class GitHub(BaseHTTPRequestHandler):
    """Stands in for GitHub: answers with what the test put in `status` and `releases`, and keeps what it was sent."""

    def do_GET(self):
        self.server.asked.append((self.path, dict(self.headers)))
        body = json.dumps(self.server.releases).encode()
        etag = f'"{hash(body)}"'
        same = self.server.status == 200 and self.headers.get("If-None-Match") == etag
        self.send_response(304 if same else self.server.status)
        self.send_header("ETag", etag)
        self.end_headers()
        if not same:
            self.wfile.write(body)

    def log_message(self, *_):
        pass


class InstalledVersionTest(support.TestInFolder):
    def read(self, contents):
        (self.folder / "version.json").write_text(contents)
        return installed_version(self.folder)

    def test_a_release_and_a_build_by_hand(self):
        self.assertEqual(self.read('{"version": "1.6.0", "release": true}'), ("1.6.0", True))
        self.assertEqual(self.read('{"version": "1.5.0", "release": false}'), ("1.5.0", False))

    def test_missing_or_damaged_is_no_release(self):
        self.assertEqual(installed_version(self.folder), ("", False))
        for broken in ("{", "[]", '{"version": "newest", "release": true}', '{"version": 16, "release": true}'):
            self.assertEqual(self.read(broken), ("", False), broken)


class UpdatesTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.github = HTTPServer(("127.0.0.1", 0), GitHub)
        self.github.asked, self.github.status, self.github.releases = [], 200, []
        threading.Thread(target=self.github.serve_forever, args=(0.01,), daemon=True).start()
        self.addCleanup(self.github.server_close)
        self.addCleanup(self.github.shutdown)
        self.now, self.daily = NOW, True
        address = f"http://127.0.0.1:{self.github.server_port}"
        for name, value in {"RELEASES_API": address, "INSTALL_DIR": "/Users/me/printshop"}.items():
            patch = mock.patch.object(updates, name, value)
            patch.start()
            self.addCleanup(patch.stop)
        patch = mock.patch.object(updates.time, "time", lambda: self.now)
        patch.start()
        self.addCleanup(patch.stop)
        self.install("1.5.0")
        self.updates = self.start()

    def start(self):
        return Updates(self.folder, self.folder / "dist", lambda: self.daily)

    def install(self, version, is_release=True):
        (self.folder / "dist").mkdir(exist_ok=True)
        (self.folder / "dist/version.json").write_text(json.dumps({"version": version, "release": is_release}))

    def check(self, *releases):
        self.github.releases = list(releases)
        self.now += 60
        self.updates.check()

    def listed(self):
        return [r["version"] for r in self.updates.view()["releases"]]

    # ── what counts ──

    def test_every_release_since_this_one_newest_first_by_number(self):
        self.check(*(release(v) for v in ("1.9.0", "1.10.0", "1.5.0", "1.4.1", "1.5.1")))
        self.assertEqual(self.listed(), ["1.10.0", "1.9.0", "1.5.1"])
        self.assertEqual(self.updates.state()["newest"], "1.10.0")

    def test_drafts_trials_and_odd_tags_dont_count(self):
        odd = [release("0", tag_name=tag) for tag in ("nightly", "v2", "v1.6.0-beta", "1.6.0", "v1.6.0\n", None)]
        self.check(release("1.6.0", draft=True), release("1.7.0", prerelease=True), *odd)
        self.assertEqual(self.listed(), [])
        self.assertEqual(self.updates.view()["install"], "current")

    def test_a_newer_version_than_any_release_is_up_to_date(self):
        self.install("2.0.0")
        self.check(release("1.6.0"))
        self.assertEqual((self.listed(), self.updates.state()["newest"]), ([], ""))

    def test_a_withdrawn_release_is_forgotten(self):
        self.check(release("1.6.0"))
        self.assertTrue(self.updates.state()["notice"])
        self.check(release("1.5.0"))
        self.assertEqual((self.listed(), self.updates.state()["notice"]), ([], False))

    def test_a_big_release_says_so(self):
        self.check(release("2.0.0"), release("1.6.0"))
        view = self.updates.view()
        self.assertEqual([r["big"] for r in view["releases"]], [True, False])
        self.assertEqual(view["install"], "big")

    def test_not_on_a_release(self):
        self.install("1.5.0", is_release=False)
        self.check(release("1.6.0"))
        view = self.updates.view()
        self.assertEqual((view["install"], view["commands"]), ("not-a-release", []))
        self.assertEqual(self.updates.state()["newest"], "1.6.0")
        self.install("", is_release=False)  # not even close to one
        self.assertEqual((self.listed(), self.updates.state()["version"]), ([], ""))

    def test_only_links_to_the_projects_own_releases(self):
        self.check(release("1.6.0", html_url="javascript:alert(1)"), release("1.7.0", body=None))
        newest, older = self.updates.view()["releases"]
        self.assertEqual((newest["notes"], older["url"]), ("", ""))

    # ── the notice ──

    def test_the_notice_goes_once_its_been_looked_at_and_comes_back_for_the_next(self):
        self.check(release("1.6.0"))
        self.updates.see({"version": "1.6.0"})
        self.assertFalse(self.updates.state()["notice"])
        self.assertEqual(self.updates.state()["newest"], "1.6.0")
        self.assertFalse(self.start().state()["notice"])  # also after a restart
        self.check(release("1.6.0"), release("1.6.1"))
        self.assertTrue(self.updates.state()["notice"])
        with self.assertRaises(ValueError):
            self.updates.see({"version": "9.9.9"})

    # ── asking GitHub ──

    def test_nothing_about_the_installation_is_sent(self):
        self.check(release("1.6.0"))
        path, headers = self.github.asked[0]
        sent = json.dumps([path, headers])
        for private in ("1.5.0", "/Users", support.PUBLIC):
            self.assertNotIn(private, sent)
        self.assertEqual(headers["User-Agent"], "printshop")

    def test_an_unchanged_list_is_kept(self):
        self.check(release("1.6.0"))
        self.updates.see({"version": "1.6.0"})
        self.check(release("1.6.0"))
        self.assertIn("If-None-Match", self.github.asked[1][1])
        self.assertEqual(self.listed(), ["1.6.0"])
        self.assertEqual(self.updates.view()["worked"], self.now)

    def test_a_failed_check_keeps_the_last_answer_and_its_date(self):
        self.check(release("1.6.0"))
        worked = self.now
        for status in (403, 429, 500):
            self.github.status = status
            with self.assertRaises(Unreachable):
                self.check()
            view = self.updates.view()
            self.assertEqual((view["worked"], view["tried"], self.listed()), (worked, self.now, ["1.6.0"]))

    def test_something_other_than_a_list_is_a_failure(self):
        self.github.releases = {"message": "Not here"}
        with self.assertRaises(Unreachable):
            self.updates.check()
        self.assertEqual(self.updates.view()["worked"], 0)

    def test_two_checks_right_after_each_other_are_one(self):
        self.check(release("1.6.0"))
        self.updates.check()
        self.assertEqual(len(self.github.asked), 1)
        self.github.status = 500
        with self.assertRaises(Unreachable):
            self.check()
        with self.assertRaises(Unreachable):  # the same answer, not "up to date"
            self.updates.check()
        self.assertEqual(len(self.github.asked), 2)

    # ── once a day ──

    def test_once_a_day_also_after_sleeping(self):
        self.assertTrue(self.updates.is_due())
        self.check()
        self.assertFalse(self.updates.is_due())
        self.now += DAY - 1
        self.assertFalse(self.updates.is_due())
        self.now += 5 * DAY
        self.assertTrue(self.updates.is_due())
        self.now -= 30 * DAY  # the clock was wrong before
        self.assertTrue(self.updates.is_due())

    def test_it_waits_longer_after_each_failure(self):
        self.github.status = 500
        for wait in (HOUR, 2 * HOUR, 4 * HOUR, 8 * HOUR, 16 * HOUR, DAY, DAY):
            with self.assertRaises(Unreachable):
                self.check()
            self.now += wait - 1
            self.assertFalse(self.updates.is_due(), wait)
            self.now += 1
            self.assertTrue(self.updates.is_due(), wait)
        self.github.status = 200
        self.check()
        self.now += HOUR
        self.assertFalse(self.updates.is_due())

    def test_the_daily_check_can_be_off_and_asking_still_works(self):
        self.daily = False
        self.assertFalse(self.updates.is_due())
        self.check(release("1.6.0"))
        self.assertEqual(self.listed(), ["1.6.0"])

    # ── the commands ──

    def test_commands_work_for_any_folder(self):
        self.check(release("1.6.0"))
        self.assertEqual(self.updates.view()["commands"], ["cd /Users/me/printshop", "git pull", "./setup.sh"])
        with mock.patch.object(updates, "INSTALL_DIR", "/Users/me/Pat's shop"):
            self.assertEqual(self.updates.view()["commands"][0], "cd '/Users/me/Pat'\"'\"'s shop'")
        with mock.patch.object(updates, "INSTALL_DIR", ""):
            self.assertEqual(self.updates.view()["commands"], ["git pull", "./setup.sh"])
