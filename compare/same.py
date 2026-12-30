"""What counts as the same in two answers, two files or two lists of what a stand-in was asked. See contracts/comparison.md."""

import re
from datetime import datetime

AT_ONCE = 2  # seconds that the servers may be apart
A_DAY = 86400

# Ids and tokens that a server makes up, by how long they are
RANDOM = re.compile(
    r"(?<![0-9A-Za-z])(?:[0-9a-f]{64}|[0-9a-f]{32}|[0-9a-f]{12}|[0-9a-f]{8}|[0-9a-f]{6})(?![0-9A-Za-z])"
    r"|(?<![\w-])(?:[\w-]{86}|[\w-]{43}|[\w-]{32})(?![\w-])",
    re.ASCII,
)
STAMP = re.compile(r"(?<![0-9A-Za-z])(\d{8}-\d{6}|\d{13})(?![0-9A-Za-z])")  # as in care.unreadable-20261230-120000.json, or milliseconds
# A part has these only once they mean something. Today's server puts each last as it comes up, so their order says
# nothing, and the new one always uses the same
AS_NEEDED = {"fits", "bed", "on_at", "position", "for_thick", "for_models", "in_use", "sn", "hours", "was_on", "was_with"}
# Which answer about the projects this was. It counts what changed since the start, and that depends on when each looked
REV = re.compile(r"g?(?=\d+-\d{13}-[0-9a-f]{8}$)")
COLORS = ("hex", "color", "hexes", "tray_color")  # these look like ids, and never are


class Comparison:
    """One case. `known` is every text that was there before, which can't be something that was just made up."""

    def __init__(self, known, now):
        self.known, self.now = known, now
        self.stands_for, self.taken = {}, set()

    def differences(self, today, new, place="", ordered=False, key=""):
        """[(place, today's, the new one's)]. `ordered` is for files, where the order of the fields matters."""
        if isinstance(today, dict) and isinstance(new, dict):
            return self.fields(today, new, place, ordered)
        if isinstance(today, list) and isinstance(new, list):
            if len(today) != len(new):
                return [(place, today, new)]
            pairs = enumerate(zip(today, new))
            return [d for i, (a, b) in pairs for d in self.differences(a, b, f"{place}[{i}]", ordered, key)]
        return [] if self.are_same(today, new, key) else [(place, today, new)]

    def fields(self, today, new, place, ordered):
        pairs, left = [], [key for key in new if key not in today]
        for key in today:
            if key in new:
                pairs.append((key, key))
            elif other := next((k for k in left if self.are_same(key, k, "")), None):
                left.remove(other)
                pairs.append((key, other))
            else:
                pairs.append((key, None))
        found = []
        for key, other in pairs:
            where = f"{place}.{key}" if place else key
            if other is None:
                found.append((where, today[key], "nothing"))
            else:
                found += self.differences(today[key], new[other], where, ordered, key)
        found += [(f"{place}.{key}" if place else key, "nothing", new[key]) for key in left]
        in_order = [[key for key in keys if key not in AS_NEEDED] for keys in ([other for _, other in pairs], new)]
        # The files themselves are in the order of their names, of which some are up to chance
        if ordered and place and not found and in_order[0] != in_order[1]:
            found.append((place, f"order: {', '.join(today)}", f"order: {', '.join(new)}"))
        return found

    def are_same(self, today, new, key):
        if isinstance(today, bool) or isinstance(new, bool):
            return today is new
        if isinstance(today, (int, float)) and isinstance(new, (int, float)):
            return today == new or self.are_same_time(today, new, key)
        if isinstance(today, str) and isinstance(new, str):
            return today == new or (key not in COLORS and self.are_same_text(today, new))
        return today is None and new is None

    def are_same_time(self, today, new, key):
        if key == "after":
            return abs(today - new) <= AT_ONCE
        for unit in (1, 1000):  # seconds, and milliseconds
            if abs(today / unit - self.now) < A_DAY and abs(today - new) <= AT_ONCE * unit:
                return True
        # Such as how long a sign-in lasts
        return today > self.now and today - self.now < 400 * A_DAY and abs(today - new) <= AT_ONCE

    def are_same_text(self, today, new):
        """The same apart from what was made up on the spot."""
        revs = [REV.match(text) for text in (today, new)]
        if all(revs):
            return revs[0][0] == revs[1][0]
        stamps = [STAMP.findall(text) for text in (today, new)]
        if len(stamps[0]) != len(stamps[1]) or not all(self.are_same_stamp(a, b) for a, b in zip(*stamps)):
            return False
        today, new = (STAMP.sub("<time>", text) for text in (today, new))
        if RANDOM.split(today) != RANDOM.split(new):
            return False
        return all(self.are_same_id(a, b) for a, b in zip(RANDOM.findall(today), RANDOM.findall(new)))

    def are_same_stamp(self, today, new):
        if today == new:
            return True
        try:
            a, b = (
                datetime.strptime(stamp, "%Y%m%d-%H%M%S").timestamp() if "-" in stamp else int(stamp) / 1000 for stamp in (today, new)
            )
        except ValueError:
            return False
        return abs(a - b) <= AT_ONCE and abs(a - self.now) < A_DAY

    def are_same_id(self, today, new):
        """Matched by where they first appear, and the same everywhere after that."""
        if today == new:
            return True
        if today in self.stands_for:
            return self.stands_for[today] == new
        if len(today) != len(new) or new in self.taken or today in self.known or new in self.known:
            return False
        self.stands_for[today] = new
        self.taken.add(new)
        return True
