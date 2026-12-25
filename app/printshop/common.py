"""Small helpers that most modules need."""

import json
import os
import re
import uuid
from datetime import date, datetime
from pathlib import Path


def log(*parts):
    print(datetime.now().strftime("%Y-%m-%d %H:%M:%S"), *parts, flush=True)


def read_json(path, default=None):
    try:
        return json.loads(Path(path).read_text())
    except FileNotFoundError:
        return default


def write_json(path, value, mode=0o644):
    """Replaces the file in one step, so a crash or power cut never leaves half of one."""
    path = Path(path)
    temporary = path.with_name(f".{path.name}.{new_id(6)}.tmp")
    descriptor = os.open(temporary, os.O_WRONLY | os.O_CREAT | os.O_EXCL, mode)
    with os.fdopen(descriptor, "w") as file:
        json.dump(value, file, indent=1, ensure_ascii=False)
        file.flush()
        os.fsync(file.fileno())
    os.replace(temporary, path)


def new_id(length=8):
    return uuid.uuid4().hex[:length]


def today():
    return date.today().isoformat()


def is_date(text):
    return bool(re.fullmatch(r"\d{4}-\d\d-\d\d", text))


def number(value, default=None):
    """The value as a float, or the default if it isn't a sensible number."""
    try:
        result = float(value)
    except (TypeError, ValueError):
        return default
    return result if abs(result) < 1e7 else default  # also turns away NaN


def text(value, length):
    """Text from the browser, trimmed and cut to size."""
    return str(value or "").strip()[:length]


def check_link(link):
    if link and not re.match(r"https?://", link):
        raise ValueError("The link needs to start with http:// or https://")


def plural(count, word):
    return f"{count} {word}" if count == 1 else f"{count} {word}s"
