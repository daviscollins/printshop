import json
import time
import unittest
from unittest import mock

import support
from printshop import ideas
from printshop.ideas import Ideas, download, fetch_picture, file_name, project_name
from printshop.projects import Projects


def design(number, title="Potion Clicker", **fields):
    return {"id": number, "title": title, "slug": "potion-clicker", "cover": ""} | fields


class NamesTest(unittest.TestCase):
    def test_titles_become_folder_names(self):
        for title, name in {
            "Mini Potion Clicker": "Mini Potion Clicker",
            "Lotus Lamp Shade, comes in 2 sizes, fits E14 / E27": "Lotus Lamp Shade",
            "Box - Small": "Box - Small",
            "AC/DC: stand": "AC-DC-stand",
            "..hidden": "hidden",
            "///": "MakerWorld 7",
            "": "MakerWorld 7",
        }.items():
            with self.subTest(title):
                self.assertEqual(project_name(design(7, title)), name)
        self.assertLessEqual(len(project_name(design(7, "word " * 60))), 70)


class IdeasTest(support.TestInFolder):
    def setUp(self):
        super().setUp()
        self.root, self.data = self.folder / "prints", self.folder / "data"
        self.root.mkdir()
        self.data.mkdir()
        self.projects = Projects(self.root, self.data)
        self.projects.scan()
        self.projects.ready = True
        self.ideas = Ideas(self.data, self.projects)
        self.designs, self.title = [], "Ideas"
        self.asked, self.link = [], ""  # without a link there's no file
        self.enterContext(mock.patch.object(ideas, "PAUSE", 0))

    def call(self, path):
        self.asked.append(path)
        if path.endswith("/listlite"):
            return {"hits": [{"id": 1, "title": "Default Collection"}, {"id": 2, "title": self.title}]}
        if "/design/" in path:
            return {"defaultInstanceId": 70}
        if "/instance/" in path:
            self.assertIn("/instance/70/f3mf", path)
            return {"name": "clicker: v1.3mf", "url": self.link}
        self.assertIn("/favorites/2/designs?", path)
        offset = int(path.partition("&offset=")[2])
        return {"total": len(self.designs), "hits": self.designs[offset : offset + 50]}

    def sync(self):
        self.ideas.sync(self.call)
        return sorted(f.name for f in self.root.iterdir())

    def test_models_become_ideas(self):
        self.designs = [design(7, cover="https://makerworld.bblmw.com/a.jpg")]
        with mock.patch.object(ideas, "fetch_picture", return_value=(support.JPEG, ".jpg")):
            self.assertEqual(self.sync(), ["Potion Clicker"])
        project = self.projects.view([])["projects"][0]
        self.assertEqual(project["status"], "idea")
        self.assertEqual(project["link"], "https://makerworld.com/en/models/7-potion-clicker")
        self.assertEqual(project["picture"], "Potion Clicker/makerworld.jpg")

    def files(self, project="Potion Clicker"):
        return sorted(f.name for f in (self.root / project).glob("*.3mf"))

    def deliver(self, contents=None):
        """From here on, downloads bring these contents."""
        self.link = "https://makerworld.bblmw.com/a.3mf?signature"
        contents = contents or support.make_3mf()

        def fake(address, path):
            self.assertEqual(address, self.link)
            path.write_bytes(contents)

        return self.enterContext(mock.patch.object(ideas, "download", side_effect=fake))

    def test_the_file_follows_once(self):
        fetched = self.deliver()
        self.designs = [design(7)]
        self.sync()
        self.assertEqual(self.files(), ["clicker-v1.3mf"])
        (self.root / "Potion Clicker/clicker-v1.3mf").unlink()
        self.projects.scan()
        self.sync()
        self.assertEqual((self.files(), fetched.call_count), ([], 1))
        self.assertEqual([f.name for f in self.data.glob(".idea-*")], [])

    def test_ideas_from_before_get_their_file_even_when_renamed(self):
        self.projects.add_idea("Clicker", "https://makerworld.com/en/models/7-potion-clicker")
        (self.data / "ideas.json").write_text('{"7": "Potion Clicker"}')
        self.deliver()
        self.sync()
        self.assertEqual(self.files("Clicker"), ["clicker-v1.3mf"])

    def test_a_project_with_a_model_is_left_alone(self):
        self.designs = [design(7)]
        self.sync()
        support.write_file(self.root / "Potion Clicker/mine.stl")
        self.projects.scan()
        fetched = self.deliver()
        with mock.patch("time.time", return_value=time.time() + 7200):
            self.sync()
        fetched.assert_not_called()

    def test_a_failure_waits_before_trying_again(self):
        self.designs = [design(7), design(8, "Other")]
        self.sync()  # 7 fails, and that ends the round
        self.assertEqual(sum("/f3mf" in path for path in self.asked), 1)
        self.deliver()
        self.sync()
        self.assertEqual((self.files(), self.files("Other")), ([], ["clicker-v1.3mf"]))
        with mock.patch("time.time", return_value=time.time() + 3700):
            self.sync()
        self.assertEqual(self.files(), ["clicker-v1.3mf"])

    def test_a_few_files_at_a_time(self):
        fetched = self.deliver()
        self.designs = [design(n, f"Thing {n}") for n in range(1, 8)]
        self.sync()
        self.assertEqual(fetched.call_count, 5)
        self.sync()
        self.assertEqual(fetched.call_count, 7)

    def test_file_names(self):
        self.assertEqual(file_name("a/b.3MF", "P"), "a-b.3mf")
        self.assertEqual(file_name(None, "P"), "P.3mf")
        self.assertLess(len(file_name("é" * 300, "P").encode()), 200)

    def test_downloads_are_checked(self):
        path = self.folder / "file"
        with mock.patch("urllib.request.urlopen") as urlopen:
            for address in ("", None, "http://a.bblmw.com/a", "https://example.com/a", "file:///etc/hosts"):
                with self.subTest(address), self.assertRaises(ValueError):
                    download(address, path)
            urlopen.assert_not_called()
            read = urlopen.return_value.__enter__.return_value.read
            read.side_effect = [b"<html>", b""]
            with self.assertRaises(ValueError):
                download("https://a.bblmw.com/a", path)
            read.side_effect = [support.make_3mf(), b""]
            download("https://a.bblmw.com/a", path)
        self.assertEqual(path.read_bytes(), support.make_3mf())

    def test_each_is_added_once(self):
        self.designs = [design(7)]
        self.sync()
        self.projects.edit({"project": "Potion Clicker", "name": "Clicker", "status": "done"})
        self.assertEqual(self.sync(), ["Clicker"])
        (self.data / "ideas.json").unlink()  # the link in project.json is enough
        self.assertEqual(self.sync(), ["Clicker"])

    def test_a_deleted_project_stays_deleted(self):
        self.designs = [design(7)]
        self.sync()
        (self.root / "Potion Clicker/project.json").unlink()
        (self.root / "Potion Clicker").rmdir()
        self.projects.scan()
        self.assertEqual(self.sync(), [])

    def test_one_taken_out_of_the_collection_stays(self):
        self.designs = [design(7)]
        self.sync()
        self.designs = []
        self.assertEqual(self.sync(), ["Potion Clicker"])

    def test_a_name_in_use_is_left_alone(self):
        support.write_file(self.root / "potion clicker/project.json", b'{"status": "done"}')
        self.projects.scan()
        self.designs = [design(7)]
        self.assertEqual(self.sync(), ["Potion Clicker 2", "potion clicker"])
        self.assertEqual(json.loads((self.root / "potion clicker/project.json").read_text()), {"status": "done"})

    def test_every_page_is_read(self):
        self.designs = [design(n, f"Thing {n}") for n in range(1, 121)]
        self.assertEqual(len(self.sync()), 120)

    def test_only_the_ideas_collection_is_read(self):
        self.designs, self.title = [design(7)], "Gifts"
        self.assertEqual(self.sync(), [])
        self.title = " IDEAS "
        self.assertEqual(self.sync(), ["Potion Clicker"])

    def test_nothing_is_asked_until_the_folder_can_be_read(self):
        self.projects.ready = False
        self.sync()
        self.assertEqual(self.asked, [])

    def test_pictures_only_come_from_makerworld(self):
        with mock.patch("urllib.request.urlopen") as urlopen:
            for address in ("http://a.bblmw.com/a.jpg", "https://example.com/a.jpg", "https://xbblmw.com/a", "", None):
                self.assertIsNone(fetch_picture(address))
            urlopen.assert_not_called()

    def test_a_link_that_is_not_an_address_is_not_shown(self):
        support.write_file(self.root / "Odd/project.json", b'{"link": "javascript:alert(1)"}')
        self.projects.scan()
        self.assertEqual(self.projects.view([])["projects"][0]["link"], "")


if __name__ == "__main__":
    unittest.main()
