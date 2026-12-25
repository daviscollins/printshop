"""
Small copies of the pictures in projects, and stills from the videos, in data/photos.
The owner's browser makes them. They're safe to delete.
"""

import hashlib
import time

from .common import new_id
from .model_names import nfc

LARGEST = 90_000
DAY = 86400


class SmallPictures:
    def __init__(self, folder):
        self.folder = folder / "photos"

    def describe(self, path, mtime, size):
        """The key comes from the path, time and size, so a replaced picture gets a new small copy."""
        key = hashlib.md5(f"{nfc(path)}|{mtime}|{size}".encode()).hexdigest()
        return {"path": path, "key": key, "small": self.file(key).is_file()}

    def file(self, key):
        return self.folder / f"{key}.jpg"

    def save(self, key, jpeg):
        if not jpeg.startswith(b"\xff\xd8\xff") or len(jpeg) > LARGEST:
            raise ValueError("That picture couldn't be read")
        self.folder.mkdir(exist_ok=True)
        temporary = self.folder / f"{key}.{new_id(6)}.tmp"
        temporary.write_bytes(jpeg)
        temporary.replace(self.file(key))

    def prune(self, kept):
        """Drops copies of pictures that are gone, but not on the same day: iCloud can be slow to show a file."""
        for file in self.folder.glob("*"):
            if file.name.split(".")[0] not in kept and time.time() - file.stat().st_mtime > DAY:
                file.unlink()
