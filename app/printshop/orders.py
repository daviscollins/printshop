"""
Turns a Bambu store order (screenshot, email, PDF or pasted text) into a list of spools and accessories.

The store prints a 5-digit color code after every filament color, e.g. "Black (30105) / Refill / 1 kg".
Those codes are unique in the catalog, so a code is an exact match. A color name without a code is accepted
only with its material close by, and is marked for checking. order_parts.py finds the accessories.
"""

import re
from typing import NamedTuple

from . import order_text
from .catalog import BY_SKU, CATALOG
from .order_lines import (
    COLOR_CODES,
    LINE,
    PRICE,
    SIZE,
    bare_quantity,
    is_bare_quantity,
    line_in,
    normalize,
    quantity_in,
)
from .order_parts import find_parts, find_product

MOST_ROWS = 4000
MATERIAL = re.compile(r"(?:PLA|PETG|PET|ABS|ASA|TPU|PC|PVA|PA6|PAHT|PPA|PPS)\b")
ORDER_NUMBER = re.compile(
    r"\border\s*(?:no\.?|number|id|#)?\s*[:#]?\s*#?\s*([A-Z]{0,5}[-_]?\d{6,24}[A-Z0-9]*)\b", re.IGNORECASE
)
MISREAD_DIGITS = str.maketrans("OoIl|", "00111")

NEW_COLOR = "This color isn't in the built-in list yet, so check the name. You can set the color after adding it."
MIXED_PACK = "A mixed pack. It was split evenly between the colors, so check the counts."
NO_QUANTITY = "No quantity found, so check it."


class Found(NamedTuple):
    """A filament in the order. It has several colors if it's a mixed pack."""

    row: int
    colors: list
    sure: bool
    note: str = ""


# ── reading a file ──


def read(raw):
    """-> what parse() returns, plus the date if the file has one and whether it was a picture"""
    if order_text.is_picture(raw):
        return combine(*map(parse, order_text.from_picture(raw))) | {"ocr": True}
    day = ""
    if order_text.is_email(raw):
        subject, day, versions = order_text.from_email(raw)
        text = max(versions, key=lambda version: len(parse(version)["items"]))
        text = f"{subject}\n{text}"
    else:
        text = order_text.from_file(raw)
    return parse(text) | {"date": day, "ocr": False}


def combine(first, second):
    """Two readings of the same picture. The one that's sure about more leads."""

    def sure_items(order):
        return sum(not item["check"] for item in order["items"])

    main, extra = (second, first) if sure_items(second) > sure_items(first) else (first, second)
    skus = {item["sku"] for item in main["items"]}
    items = main["items"] + [i for i in extra["items"] if not i.get("part") and i["sku"] not in skus]
    # They can spell an accessory differently, so only add some if the other reading saw more of that kind
    for kind in ("plate", "nozzle", "gear", "care"):
        seen = [i for i in main["items"] if i.get("part") == kind]
        also_seen = [i for i in extra["items"] if i.get("part") == kind]
        if len(also_seen) > len(seen):
            names = {name_without_size(i) for i in seen}
            items += [i for i in also_seen if name_without_size(i) not in names]
    return main | {
        "items": items,
        "order": main["order"] or extra["order"],
        "unsure": [] if items else main["unsure"],
    }


def name_without_size(item):
    return re.sub(r"^0\.\d mm ", "", item["line"]).lower()


# ── finding what was ordered in the text ──


def parse(text):
    rows = [re.sub(r"[ \t\u00a0\u200b-\u200d\ufeff]+", " ", row).strip() for row in text.splitlines()]
    rows = [row for row in rows if row][:MOST_ROWS]
    found, unsure = find_colors(rows)
    items, taken = make_items(rows, found)
    items += find_parts(rows, taken)
    for i, row in enumerate(rows):
        is_pack = re.search(r"(?i)\bpack\b", row) and MATERIAL.search(row)
        if is_pack and not any(0 <= f.row - i <= 3 for f in found):
            unsure.append(row[:200])
    number = ORDER_NUMBER.search("\n".join(rows))
    return {
        "items": merge(items),
        "unsure": list(dict.fromkeys(unsure))[:12],
        "order": number[1].upper() if number else "",
        "date": "",
    }


def merge(items):
    """Adds up items that are listed more than once."""
    merged = {}
    for item in items:
        key = (item["sku"], item["refill"], item["total"])
        if key in merged:
            merged[key]["qty"] += item["qty"]
            merged[key]["check"] = merged[key]["check"] or item["check"]
        else:
            merged[key] = dict(item)
    return list(merged.values())


def find_colors(rows):
    """-> ([Found], rows that look like filament but aren't recognized)"""
    found, unsure = [], []
    for i, row in enumerate(rows):
        nearby = [row, *reversed(rows[max(0, i - 3) : i])]
        material = next(filter(None, map(line_in, nearby)), None)
        matches = find_codes(i, row, material) or find_bare_code(i, row)
        if not matches and material and re.search(r"(?i)\b(refill|with spool)\b", row) and SIZE.search(row):
            color = find_color_name(LINE.sub(" ", row), material)
            if color:
                matches = [Found(i, [color], False, "Matched by color name only.")]
            else:
                unsure.append(" ".join(rows[max(0, i - 1) : i + 1])[:200])
        found += matches
    return found, unsure


def find_codes(i, row, material):
    """Color codes in brackets."""
    found = []
    for match in COLOR_CODES.finditer(row):
        codes = [c.translate(MISREAD_DIGITS) for c in re.split(r"[\s,/&+]+", match[1]) if c]
        colors = [BY_SKU[c] for c in codes if c in BY_SKU]
        before = row[: match.start()]
        if colors and len(colors) == len(codes):
            named = normalize(colors[0]["name"]) in normalize(before)
            sure = len(colors) > 1 or named or material == colors[0]["line"]
            found.append(Found(i, colors, sure))
        elif material and len(codes) == 1 and re.search(r"/|\bkg\b", row):  # newer than the catalog
            name = re.split(r"\s[-–/]\s", before.strip())[-1].strip(" -–") or f"Color {codes[0]}"
            color = {"sku": codes[0], "line": material, "name": name[:60], "hex": [], "clear": False}
            found.append(Found(i, [color], False, NEW_COLOR))
    return found


def find_bare_code(i, row):
    """A code whose brackets were lost in a screenshot. Its color has to be named too."""
    for code in re.findall(r"(?<!\d)(\d{5})(?!\d)", row):
        color = BY_SKU.get(code)
        if color and contains_phrase(row, color["name"]):
            return [Found(i, [color], True)]
    return []


def contains_phrase(text, phrase):
    return f" {normalize(phrase)} " in f" {normalize(text)} "


def find_color_name(text, line):
    """The color of `line` named in the text. The longest name wins: Jade White over White."""
    named = [c for c in CATALOG if c["line"] == line and contains_phrase(text, c["name"])]
    return max(named, key=lambda c: len(c["name"]), default=None)


def make_items(rows, found):
    """-> (items, the rows that belong to them)"""
    items, taken, is_above = [], set(), None
    for n, match in enumerate(found):
        previous = found[n - 1].row if n else -1
        following = found[n + 1].row if n + 1 < len(found) else len(rows)
        start, end = find_block(rows, match.row, previous, following)
        taken |= rows_of(rows, match.row, start, end)
        block = rows[start:end][:9]
        if following == len(rows):
            block = block[: find_totals(block, match.row - start)]

        if is_above is None:  # some pages put the quantity over the title
            is_above = start > 0 and is_bare_quantity(rows[start - 1])
        quantity = quantity_in(block)
        if quantity is None and is_above:
            above = start - 1
            quantity = int(rows[above]) if above > previous and is_bare_quantity(rows[above]) else None
        elif quantity is None:
            quantity = bare_quantity(block)

        nearby = [rows[match.row], *block]
        grams, packs = find_size(nearby)
        refill = any(re.search(r"(?i)\brefill\b", row) for row in rows[match.row : min(match.row + 2, end)])
        items += split_colors(match, quantity, packs, grams, refill)
    return items, taken


def find_block(rows, row, previous, following):
    """-> (first, end) of the rows about one filament: from its title up to the next item's title"""
    start = row
    while start - 1 > previous and row - start < 3 and not line_in(rows[start]):
        start -= 1
    if not line_in(rows[start]):
        start = row

    end = following
    while end - 1 > row and end < len(rows) and not line_in(rows[end]) and following - end < 3:
        end -= 1
    if following < len(rows) and not line_in(rows[end]):
        end = following
    end = max(end, row + 1)
    # An accessory can come before the next filament
    return start, next((k for k in range(row + 1, end) if find_product(rows[k])), end)


def rows_of(rows, row, start, end):
    """A filament's rows, up to its price."""
    price = next((k for k in range(row + 1, end) if PRICE.search(rows[k])), end - 1)
    return set(range(start, price + 1))


def find_totals(block, after):
    for k, row in enumerate(block):
        if k > after and re.search(r"(?i)\b(subtotal|total|shipping|discount)\b", row):
            return k
    return None


def find_size(rows):
    """-> (grams in a spool, spools in a pack)"""
    size = next(filter(None, map(SIZE.search, rows)), None)
    if not size:
        return 1000, 1
    grams = float(size[1]) * (1000 if size[2].lower() == "kg" else 1)
    return grams if 50 <= grams <= 10000 else 1000, int(size[3] or 1)


def split_colors(match, quantity, packs, grams, refill):
    """One item for each color, with an even share of the spools."""
    note, sure = match.note, match.sure
    if quantity is None:
        quantity, sure, note = 1, False, f"{note} {NO_QUANTITY}".strip()
    if len(match.colors) > 1:
        sure, note = False, MIXED_PACK
    share, extra = divmod(quantity * packs, len(match.colors))
    return [
        {
            "sku": color["sku"],
            "line": color["line"],
            "color": color["name"],
            "hex": color["hex"],
            "clear": color["clear"],
            "qty": max(1, share + (1 if i < extra else 0)),
            "total": grams,
            "refill": refill,
            "check": "" if sure else note or "Check this one.",
        }
        for i, color in enumerate(match.colors)
    ]
