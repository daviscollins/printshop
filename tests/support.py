"""What the tests share. Importing it makes the server's modules importable."""

import io
import json
import os
import shutil
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PUBLIC = "shop.example.test"
LONG_AGO = 1_750_000_000

sys.path.insert(0, str(ROOT / "app"))
sys.dont_write_bytecode = True
os.environ["PUBLIC_HOST"] = PUBLIC

PNG = b"\x89PNG\r\n\x1a\n" + bytes(1000)
JPEG = b"\xff\xd8\xff" + bytes(500)


class TestInFolder(unittest.TestCase):
    """Gives every test an empty folder of its own."""

    def setUp(self):
        self.folder = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.folder)


def write_file(path, contents=b"solid", age=0):
    """A file that was last changed a while ago, so it counts as fully saved."""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(contents)
    os.utime(path, (LONG_AGO - age, LONG_AGO - age))


def make_3mf(settings=None, shape="a", picture=PNG):
    """A 3MF the way Bambu Studio writes them, with one object printed in the first of two filaments."""
    settings = {
        "filament_colour": ["#FF0000FF", "#00FF0080"],
        "filament_settings_id": ["Bambu PLA Basic @BBL P2S", "Bambu PETG Basic (0.4)"],
    } | (settings or {})
    objects = (
        '<config><object id="1"><metadata key="name" value="ears.stl"/><metadata key="extruder" value="1"/>'
        "</object><plate/></config>"
    )
    file = io.BytesIO()
    with zipfile.ZipFile(file, "w") as archive:
        archive.writestr("3D/3dmodel.model", '<model><metadata name="Title">Puppy &amp;amp; co</metadata></model>')
        archive.writestr("3D/Objects/object_1.model", f"<triangles>{shape}</triangles>")
        archive.writestr("Metadata/project_settings.config", json.dumps(settings))
        archive.writestr("Metadata/model_settings.config", objects)
        if picture:
            archive.writestr("Metadata/plate_1.png", picture)
    return file.getvalue()
