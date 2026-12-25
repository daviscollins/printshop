"""Works out from file names which files are versions of the same part."""

import re
import unicodedata

MODEL_ENDINGS = r"(\.(3mf|stl|step|stp|obj|f3d|scad|gcode))+(?=\s|$)"

# Words that say which version a file is, rather than what it is
VERSION_WORD = re.compile(
    r"""^(
        v\d+ | \d+(\.\d+)?(mm|deg|x)? | final | fixed | copy | new | old | redesign | regular | original |
        edit(ed)? | test | slow | fast | quality | supports? | no | with |
        p1s | p1p | p2s | x1c? | x2d | a1 | a1m | h2d | mini(?=\d) |
        pla | petg | abs | asa | tpu | basic | matte | silk\+? | cf | hf | translucent | galaxy
    )$""",
    re.IGNORECASE | re.VERBOSE,
)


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


def core_words(name):
    """The words before the first one that only says which version it is."""
    all_words = words(name)
    for i, word in enumerate(all_words):
        if i and VERSION_WORD.match(word):
            return all_words[:i]
    return all_words


def group(names):
    """{file name: part name}. puppy_110mm, puppy_v3 and puppy_small_ears are one part; base and clip are two."""
    cores = {name: tuple(w.lower() for w in core_words(name)) for name in names}
    shortest_first = sorted(set(cores.values()), key=len)

    def starts_a_group(start, core):
        # Two shared words are only enough if nearly everything is shared
        return len(start) >= 2 and core[: len(start)] == start and (len(start) >= 3 or len(core) - len(start) <= 1)

    labels, parts = {}, {}
    for name in names:
        core = cores[name]
        part = next((start for start in shortest_first if starts_a_group(start, core)), core)
        # The first file in a group decides how its name is written
        parts[name] = labels.setdefault(part, " ".join(core_words(name)[: len(part)]))
    return parts


def version_label(name, part):
    """What's left of a file's name without the part's name."""
    all_words, part_words = words(name), part.lower().split()
    if [w.lower() for w in all_words[: len(part_words)]] == part_words:
        all_words = all_words[len(part_words) :]
    return " ".join(all_words)
