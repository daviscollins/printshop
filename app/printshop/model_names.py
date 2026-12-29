"""Works out from file names which files belong to the same piece of a project, and what to call them."""

import os
import re
import unicodedata

MODEL_ENDINGS = r"(\.(3mf|stl|step|stp|obj|f3d|scad|gcode))+(?=\s|$)"

# What can differ between two names of the same piece: version numbers, measurements, printers and materials
MARK = re.compile(
    r"""^(
        v\d+(\.\d+)* | \d+(\.\d+)?(mm|deg) |
        p1s | p1p | p2s | p3c | x1c? | x1e | x2d | h2[a-z] | h3c | a1 | a1m | a1mini |
        pla | petg | abs | asa | tpu | basic | matte | silk\+? | cf | hf | translucent | galaxy
    )$""",
    re.IGNORECASE | re.VERBOSE,
)

# Words for a revision or a setup. They only count after the whole name of another file.
REVISION = re.compile(
    r"^(final|fixed|copy|new|old|redesign|regular|original|edit(ed)?|test|slow|fast|quality|supports?|no|with)$",
    re.IGNORECASE,
)

# What printshop adds to the name of a file it brings back
BROUGHT_BACK = re.compile(r" \(from [A-Z][a-z]{2} \d+ \d+\.\d\d [AP]M\)(?=\.)")


def nfc(text):
    """macOS can store é as e + accent. This is the form everything is compared in."""
    return unicodedata.normalize("NFC", text)


def simplify(text):
    """Lowercase words with single spaces, for comparing names."""
    return re.sub(r"[\W_]+", " ", nfc(text or "").lower()).strip()


def words(name):
    stem = re.sub(MODEL_ENDINGS, "", nfc(name), flags=re.IGNORECASE)
    if not re.search(r"[\s_-]", stem):
        stem = re.sub(r"(?<=[a-z])(?=[A-Z][a-z])", " ", stem)  # ToothpasteRoller
    return [w for w in re.split(r"[\s_\-]+", re.sub(r"[(),\[\]]", " ", stem)) if w]


def _name_words(path):
    return words(BROUGHT_BACK.sub("", os.path.basename(path)))


def _is_extra(word):
    return bool(MARK.match(word) or REVISION.match(word))


def _without_end(all_words, is_extra):
    """The words before the ones at the end that only say which one it is. The first word always stays."""
    end = len(all_words)
    while end > 1 and is_extra(all_words[end - 1]):
        end -= 1
    return all_words[:end]


def _same_piece(a, b):
    """Do two files clearly belong together? `a` and `b` are (folder, lowercase words)."""
    if a[0] != b[0]:
        return False
    short, long = sorted((a[1], b[1]), key=len)
    if _without_end(short, MARK.match) == _without_end(long, MARK.match):
        return True
    return long[: len(short)] == short and all(_is_extra(w) for w in long[len(short) :])


def _shared_words(paths):
    """The words that all these names start with."""
    first, *others = [_name_words(p) for p in paths]
    for other in others:
        same = 0
        while same < min(len(first), len(other)) and first[same].lower() == other[same].lower():
            same += 1
        first = first[:same]
    return first


def group(paths, recorded):
    """
    {path: the name of its piece}, for the model files of one project. `recorded` is {path: piece} for the files that
    were put in one by hand. The others are only put together when their names clearly match: a piece too many is
    easily joined, but a wrong one hides what's there.
    """
    paths = sorted(paths)
    keys = {}
    for path in paths:
        joined = " ".join(w.lower() for w in _name_words(path)).replace("a1 mini", "a1mini")
        keys[path] = (nfc(os.path.dirname(path)), joined.split(" "))

    def match(some, others):
        return any(_same_piece(keys[a], keys[b]) for a in some for b in others)

    pieces = {}  # {name in lowercase: [name, its files]}
    for path in paths:
        if path in recorded:
            pieces.setdefault(recorded[path].lower(), [recorded[path], []])[1].append(path)
    by_hand = {key: list(files) for key, (_, files) in pieces.items()}

    groups = []
    for path in paths:
        if path not in recorded:
            linked = [g for g in groups if match([path], g)]
            groups = [g for g in groups if g not in linked] + [sum(linked, []) + [path]]
    unnamed = []
    for files in groups:
        near = [key for key, others in by_hand.items() if match(files, others)]
        if len(near) == 1:
            pieces[near[0]][1].extend(files)
        else:
            unnamed.append(files)

    # Named after the words they share, with as much of the rest as it takes to tell them apart
    full = [" ".join(_shared_words(files)) for files in unnamed]
    short = [
        " ".join(_without_end(_shared_words(files), _is_extra)) if len(files) > 1 else name
        for files, name in zip(unnamed, full, strict=True)
    ]
    names = [s if _once(s, short) else f for s, f in zip(short, full, strict=True)]
    for files, name in zip(unnamed, names, strict=True):
        folder = os.path.dirname(files[0])
        if folder and not _once(name, names):
            name = f"{folder} {name}"
        pieces.setdefault(name.lower(), [name, []])[1].extend(files)
    return {path: name for name, files in pieces.values() for path in files}


def _once(name, names):
    return sum(n.lower() == name.lower() for n in names) == 1


def file_labels(paths, piece):
    """{path: what to call it inside its piece}: what's left of its name, or all of it if nothing is."""
    if len(paths) == 1:
        return {paths[0]: " ".join(_all_words(paths[0]))}
    starts = [piece.lower().split(), [w.lower() for w in _shared_words(paths)]]
    labels = {}
    for path in paths:
        name = _all_words(path)
        start = next((s for s in starts if s and [w.lower() for w in name[: len(s)]] == s), [])
        labels[path] = " ".join(name[len(start) :] or name)
    for add in (lambda p: os.path.splitext(p)[1][1:].upper(), os.path.dirname):
        every = list(labels.values())
        labels = {p: label if _once(label, every) else f"{label} {add(p)}".strip() for p, label in labels.items()}
    return labels


def _all_words(path):
    return words(os.path.basename(path))
