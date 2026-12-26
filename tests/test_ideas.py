import json
import unittest
from unittest import mock

import support
from printshop import ideas
from printshop.ideas import Ideas, fetch_picture, project_name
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
        self.asked = []

    def call(self, path):
        self.asked.append(path)
        if path.endswith("/listlite"):
            return {"hits": [{"id": 1, "title": "Default Collection"}, {"id": 2, "title": self.title}]}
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
