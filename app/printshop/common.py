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


def load_json(path, kind):
    """
    What's in one of printshop's own files, or an empty `kind` (dict or list) if there isn't one. A file that
    can't be read is renamed, never replaced, so what was in it can still be put right by hand.
    """
    path = Path(path)
    try:
        value = read_json(path)
        if value is None or isinstance(value, kind):
            return kind() if value is None else value
    except ValueError:
        pass
    set_aside(path)
    return kind()


def set_aside(path):
    aside = path.with_name(f"{path.stem}.unreadable-{datetime.now():%Y%m%d-%H%M%S}{path.suffix}")
    path.rename(aside)
    log(f"{path.name} couldn't be read, so it's now {aside.name} and a new one was started")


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


def write_over(path, value, mode=0o644, is_fine=lambda saved: isinstance(saved, dict)):
    """write_json for a file that's read each time it's needed. One that can't be read is renamed first."""
    try:
        saved = read_json(path)
        damaged = saved is not None and not is_fine(saved)
    except ValueError:
        damaged = True
    if damaged:
        set_aside(path)
    write_json(path, value, mode)


def new_id(length=8):
    return uuid.uuid4().hex[:length]


def today():
    return date.today().isoformat()


def is_date(text):
    return bool(re.fullmatch(r"\d{4}-\d\d-\d\d", text))


def number(value, default=None, limit=1e7):
    """The value as a float, or the default if it isn't a sensible number."""
    try:
        result = float(value)
    except (TypeError, ValueError):
        return default
    return result if abs(result) < limit else default  # also turns away NaN


def text(value, length):
    """Text from the browser, trimmed and cut to size."""
    return str(value or "").strip()[:length]


def check_link(link):
    if link and not re.match(r"https?://", link):
        raise ValueError("The link needs to start with http:// or https://")


def plural(count, word):
    return f"{count} {word}" if count == 1 else f"{count} {word}s"
