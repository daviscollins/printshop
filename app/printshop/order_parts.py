"""
Finds accessories in an order: plates, hotends, AMS units and spares.

They have no codes, so they're recognized by product name, and need a price or a quantity next to them.
Anything else that looks like a product is offered with a quantity of 0.
"""

import re
from typing import NamedTuple

from .order_lines import (
    COLOR_CODES,
    PRICE,
    bare_quantity,
    is_bare_quantity,
    line_in,
    normalize,
    quantity_in,
)

MOST_PARTS = 40
LONGEST_ROW = 130  # anything longer is a paragraph, not a product

# The products it knows: kind, name to use ("" for the name on the order), and what to look for.
# The first match wins, so spares for a hotend come before hotends.
PRODUCTS = [
    (kind, name, re.compile(pattern, re.IGNORECASE))
    for kind, name, pattern in (
        ("care", "Silicone sock", r"silicone\s+socks?"),
        ("care", "Purge wiper", r"purge\s+wiper"),
        ("care", "Flow blocker", r"flow\s+blocker"),
        ("care", "Nozzle wiping pad", r"nozzle\s+wip(?:ing|er)s?(?:\s+pads?)?"),
        ("care", "AMS lite rotary spool holder", r"rotary\s+spool\s+holder"),
        ("care", "AMS lite feeder unit", r"AMS\s?lite\b.{0,24}\bfeeder|\bfeeder\b.{0,24}\bAMS\s?lite"),
        ("care", "Nozzle cleaning sponge", r"cleaning\s+sponge"),
        ("care", "Cleaning wipes", r"cleaning\s+wipes?"),
        ("care", "PTFE adapter cleaning pad", r"filament\s+cleaning\s+pad"),
        ("care", "Molecular sieve desiccant", r"molecular\s+sieve"),
        ("care", "Silicone desiccant", r"silic(?:one|a)(?:\s+gel)?\s+desiccant"),
        ("care", "Desiccant", r"\bdesiccants?\b"),
        ("care", "PTFE tube", r"\bPTFE\s+tub(?:e|es|ing)\b(?!\s+bracket)"),
        ("care", "FEP tube", r"\bFEP\s+tub(?:e|es|ing)\b"),
        ("care", "Grease for Toolhead", r"\bgrease\s+for\s+(?:the\s+)?tool\s?head|tool\s?head\s+grease"),
        ("care", "Lubricant grease", r"\bgrease\b"),
        ("care", "Lubricant oil", r"lubricant\s+oil|lubricating\s+oil"),
        ("care", "Glue stick", r"glue\s+sticks?"),
        ("care", "Liquid glue", r"liquid\s+glue"),
        ("care", "Filament cutter", r"filament\s+cutter(?!\s+(?:lever|stopper))"),
        ("care", "Maintenance kit", r"maintenance\s+kit"),
        ("care", "Scraper", r"\bscrapers?\b"),
        ("care", "Air filter", r"(?:air|carbon|hepa)\s+filter"),
        ("care", "Unclogging pin", r"unclogging"),
        (
            "care",
            "",
            r"heating\s+assembly|cutter\s+(?:lever|stopper)|tube\s+bracket|\bbelts?\b|cooling\s+fan|\bthermistor\b",
        ),
        ("plate", "Cool Plate SuperTack Pro", r"super\s?tack\s+pro"),
        ("plate", "Cool Plate SuperTack", r"super\s?tack"),
        ("plate", "Textured PEI plate", r"(?<!dual[- ])textured\s+pei"),
        ("plate", "Dual-texture PEI plate", r"dual[- ]textured?"),
        (
            "plate",
            "",
            r"\bholo\w*\b.{0,40}\b(?:plate|sheet)\b|\b(?:plate|sheet)\b.{0,40}\bholo|effect\s+plate",
        ),
        ("plate", "Smooth PEI plate", r"smooth\s+pei"),
        ("plate", "Engineering plate", r"engineering\s+plate"),
        (
            "plate",
            "",
            r"\b(?:build|cool|print|PEI|PEO|PET|glacier|temp(?:erature)?|spring\s+steel)\s+(?:plate|sheet)s?\b",
        ),
        ("other", "AMS 2 Pro switching adapter", r"switching\s+adapter"),
        ("other", "AMS 3P filament dryer", r"filament\s+dryer\b.{0,12}\bAMS\s?3P|\bAMS\s?3P\b.{0,12}\bdryer"),
        ("other", "External AMS buffer", r"buffer\s+for\s+external\s+AMS|external\s+AMS\s+buffer"),
        ("other", "Ceramic bypass feed", r"ceramic\s+bypass"),
        ("other", "BirdsEye camera", r"birds?.?\s?eye\s+camera"),
        ("other", "DrawTool", r"\bdraw\s?tool"),
        ("other", "CutTool", r"\bcut\s?tool"),
        ("other", "Filament Track Switch", r"filament\s+track\s+switch"),
        (
            "other",
            "",
            r"\bAMS\b.{0,24}\b(?:adapter|hub|power|cable|mount|riser|kit|buffer)\b|filament\s+buffer",
        ),
        ("gear", "AMS 2 Pro", r"\bAMS\s?2\s?Pro\b"),
        ("gear", "AMS HT", r"\bAMS\s?HT\b"),
        ("gear", "AMS lite", r"\bAMS\s?lite\b"),
        ("gear", "AMS", r"^\W*(?:bambu(?:\s+lab)?\s+)?AMS\b(?!\s?3[HP])"),
        ("gear", "", r"\b3D\s+printer\b(?!\s+(?:tool|part|stand|mat|accessor))|\b(?:P2S|P1S|A1(?:\s?mini)?|[HP]3C)\s+combo\b"),
        ("tool", "PrintTool", r"\bprint\s?tool\b"),
        ("nozzle", "Hotend for 2.85 mm filament", r"hot\s?ends?\b.{0,12}\b2\.85|\b2\.85.{0,20}\bhot\s?ends?\b"),
        ("nozzle", "High flow hotend", r"high[- ]flow.{0,40}(?:hot\s?end|nozzle)"),
        ("nozzle", "Hotend kit", r"hot\s?ends?\s+kit"),
        ("nozzle", "Hotend", r"hot\s?ends?\b"),
        ("nozzle", "Nozzle", r"\bnozzles?\b"),
        (
            "other",
            "",
            r"damper\s+feet|spool\s+holder|reusable\s+spool|\btool\s?kit\b|\bled\b.{0,20}\blight|\bcamera\b"
            r"|\btouchscreen\b|cyberbrick|vision\s+encoder",
        ),
    )
]
MATERIALS = {"h": "Hardened steel", "s": "Stainless steel", "t": "Tungsten carbide"}
NOZZLE_MATERIAL = re.compile(r"(?:hardened|stainless)(?:\s+steel)?|tungsten(?:\s+carbide)?", re.IGNORECASE)
# In "0.2 / 0.4 mm" only the last one has its unit
NOZZLE_SIZE = re.compile(r"(?<![\d.])(0\.[2-8])0?(?:\s?mm|(?=\s*(?:[+/&,]|and\b)\s*0\.[2-8]))", re.IGNORECASE)

# Capitals only: "x1" is a quantity
PRINTER = re.compile(
    r"(?<![\w-])(?:X1(?:\s?-?Carbon|C|E)?|X2D?|P1[SP]?|P2S?|A1(?:\s?mini)?|A2L?|H2[DSC]?|H3C?|P3C)(?![\w-])"
)
TOTALS = re.compile(r"\b(?:sub\s?total|order\s+total|grand\s+total|order\s+summary)\b", re.IGNORECASE)
ADS = re.compile(r"you\s+may\s+also|also\s+(?:like|bought)|recommend|best\s?sellers?|shop\s+now", re.IGNORECASE)
NOT_A_PRODUCT = re.compile(
    r"\b(?:shipping|ship to|discount|coupon|tax|total|payment|visa|mastercard|paypal|order|thank|track|address"
    r"|invoice|refund|return|gift\s?card|points?|saved?|qty|quantity|delivery|delivered|estimated|warranty|review"
    r"|help|contact|view|buy again|arriv\w+|street|usd)\b|@|https?:|\b[A-Z]{2}\s+\d{5}\b",
    re.IGNORECASE,
)


class Head(NamedTuple):
    """Where a product starts. The name is "" for a kind of product it knows without a name, None for an unknown one."""

    row: int
    kind: str
    name: str | None


def find_product(text):
    """-> (kind, name) if the text names an accessory"""
    if len(text) <= LONGEST_ROW:
        for kind, name, pattern in PRODUCTS:
            if pattern.search(text):
                return kind, name
    return None


def clean(row):
    """A product line without its price, quantity and the brand."""
    row = PRICE.sub(" ", row)
    row = re.sub(
        r"(?i)\b(?:qty|quantity)\s*[:.]?\s*[x×]?\s*\d{1,2}\b"
        r"|(?<![\w*/.])[x×✕*]\s?\d{1,2}(?![\w.])"
        r"|(?<![\w.$])\d{1,2}\s?[x×✕](?!\w)",
        " ",
        row,
    )
    row = re.sub(r"\s+", " ", row).strip()
    row = re.sub(r"(?i)^\W*bambu(?:\s+lab)?\s+(?=\w)", "", row)
    row = re.sub(r"^(?:[\W_]+|\d\s+(?=\S*[/\d]))", "", row)  # specks a screenshot reading picks up
    return row.strip(" -–|,:;*•._")[:90]


def has_price(rows):
    return any(PRICE.search(row) for row in rows)


def row_quantity(row):
    """Like quantity_in, but a row can also end in "*2", and "P1S x1" isn't confused by the printer's name."""
    if len(row) >= 4:
        row = re.sub(r"\s\*\s?(\d{1,2})$", r" x\1", PRINTER.sub(" ", row))
    return quantity_in([row])


def find_parts(rows, taken):
    """Accessories in the rows that aren't `taken` by a filament. -> items"""
    stop = last_row(rows, taken)
    heads = find_known(rows, stop, taken)
    heads = sorted(heads + find_unknown(rows, stop, taken, {head.row for head in heads}))
    if not heads:
        return []
    before_first = heads[0].row - 1
    # Some pages put the quantity over the title
    is_above = before_first >= 0 and before_first not in taken and is_bare_quantity(rows[before_first])
    items = []
    for i, head in enumerate(heads):
        limits = [heads[i + 1].row if i + 1 < len(heads) else stop, head.row + 6]
        limits += [row for row in taken if row > head.row]
        block = rows[head.row : min(limits)]
        quantity = find_quantity(rows, head.row, block, is_above)
        if quantity or has_price(block):  # or else it's only mentioned in passing
            items += split_set(make_item(head, block, quantity), block)
    return items[:MOST_PARTS]


def last_row(rows, taken):
    """Where the products end: at the totals, or at the advertisements."""
    seen_product = False
    for i, row in enumerate(rows):
        if ADS.search(row) or (seen_product and TOTALS.search(row)):
            return i
        seen_product = seen_product or i in taken or bool(find_product(row))
    return len(rows)


def find_known(rows, stop, taken):
    heads, last = [], None
    for i in range(stop):
        if i in taken:
            last = None
            continue
        product = find_product(rows[i])
        if not product:
            continue
        if last is not None and (is_option(rows, heads[-1], i, product) or is_wrapped(rows, last, i)):
            continue
        heads.append(Head(i, *join_title(rows, i, product, last, taken)))
        last = i
    return heads


def is_option(rows, head, i, product):
    """The option line under a title, or a title that wrapped."""
    kind, name = product
    same = kind == head.kind and (kind != "care" or name == head.name)
    if not same or i - head.row > 2 or has_price(rows[head.row : i]):
        return False
    if any(map(is_bare_quantity, rows[head.row + 1 : i])):
        return False
    return not (row_quantity(rows[i]) and any(map(row_quantity, rows[head.row : i])))


def is_wrapped(rows, last, i):
    """A title that goes on in this row, like "Silicone Sock for" / "Hotend"."""
    only_prices_between = all(PRICE.fullmatch(row.strip()) for row in rows[last + 1 : i])
    unfinished = re.search(r"(?i)(?:\bfor|\bwith|\band|[-–/&])\W*$", rows[last])
    return bool(only_prices_between and unfinished and not row_quantity(rows[last]))


def join_title(rows, i, product, last, taken):
    """A title that began in the row above: "Bambu High Flow" / "Hotend - H2/P2S/X2D" is a high flow hotend."""
    above = i - 1
    if above < 0 or above in taken or above == last:
        return product
    if has_price([rows[above]]) or is_bare_quantity(rows[above]) or len(rows[above]) >= 40:
        return product
    joined = find_product(f"{rows[above]} {rows[i]}")
    return joined if joined and joined[0] == product[0] and joined[1] else product


def find_unknown(rows, stop, taken, known):
    """Products it doesn't know: a name, with a price right after it."""
    heads, known = [], set(known)
    for i in range(stop):
        if i in taken or i in known or not looks_like_product(rows[i]):
            continue
        under_known = any(0 < i - head <= 3 and not has_price(rows[head:i]) for head in known)
        under_filament = (i - 1 in taken or i - 2 in taken) and not has_price([rows[i]])
        if under_known or under_filament:
            continue
        price = next((k for k in range(i, min(i + 4, stop)) if PRICE.search(rows[k])), None)
        if price is not None and not any(k in known or k in taken for k in range(i + 1, price + 1)):
            heads.append(Head(i, "other", None))
            known.add(i)
    return heads


def looks_like_product(row):
    name = clean(row)
    if len(name) > 80 or len(re.findall(r"[A-Za-z]{3,}", name)) < 2:
        return False
    return not (NOT_A_PRODUCT.search(row) or line_in(row) or COLOR_CODES.search(row))


def find_quantity(rows, start, block, is_above):
    quantity = next(filter(None, map(row_quantity, block)), None)
    if quantity:
        return quantity
    if is_above:
        return int(rows[start - 1]) if is_bare_quantity(rows[start - 1]) else None
    return bare_quantity(block)


def make_item(head, block, quantity):
    kind, name = head.kind, head.name
    text = " ".join(map(clean, block[: end_of_description(block) + 1]))
    if name is not None and name != "High flow hotend":
        # The option can be more exact than the title: "SuperTack Series", then "SuperTack Pro"
        exact = (n for k, n, pattern in PRODUCTS if k == kind and n and pattern.search(text))
        name = next(exact, name)
    title = clean(block[0])
    line, size = name or title, ""
    if kind in ("nozzle", "tool") and (found := re.search(r"(?<![\d.])(0\.[2-8])\s?mm", text)):
        size = found[1]
        if kind == "nozzle":
            line = f"{size} mm {line[0].lower()}{line[1:]}"
    detail = describe(kind, name, title, find_option(block), text)

    quantity_note = "" if quantity else "No quantity found, so check it."
    if name is None:
        quantity, note = 0, "Not a product printshop knows. Press + if you want to add it."
    else:
        note = quantity_note
    return {
        "part": kind,
        "printers": listed_printers(kind, text),
        "sku": "p:" + normalize(f"{line} {detail}"),
        "line": line[:80],
        "color": detail[:80],
        "size": size,
        "hex": [],
        "clear": False,
        "qty": 1 if quantity is None else quantity,
        "total": 0,
        "refill": False,
        "check": note,
    }


def split_set(item, block):
    """A set of hotends, like "0.2mm + 0.4mm", is one of each size. -> items"""
    if item["part"] != "nozzle":
        return [item]
    title, *options = map(clean, block[: end_of_description(block) + 1])
    # A title can list every size it's sold in, so what was picked under it counts first
    text = next((t for t in (" ".join(options), title) if NOZZLE_SIZE.search(t)), "")
    found = list(NOZZLE_SIZE.finditer(text))
    if {size[1] for size in found} <= {item["size"]}:
        return [item]
    # Each size's material is written after it, or before it if the first one's is
    before = NOZZLE_MATERIAL.search(text[: found[0].start()])
    edges = [0, *(size.end() for size in found)] if before else [*(size.start() for size in found), len(text)]
    name = re.sub(r"^0\.\d mm ", "", item["line"])
    named = NOZZLE_MATERIAL.findall(text) or NOZZLE_MATERIAL.findall(title)
    items = {}
    for i, size in enumerate(found):
        material = NOZZLE_MATERIAL.search(text[edges[i] : edges[i + 1]])
        word = material[0] if material else named[0] if len(named) == 1 else ""
        detail = MATERIALS[word[0].lower()] if word else ""
        line = f"{size[1]} mm {name}"
        sku = "p:" + normalize(f"{line} {detail}")
        items.setdefault(size[1], item | {"line": line, "color": detail, "size": size[1], "sku": sku})
    return list(items.values())


def end_of_description(block):
    """The price ends it, but it can sit beside the title with the option under it."""
    end = next((k for k, row in enumerate(block) if PRICE.search(row)), len(block) - 1)
    while end + 1 < len(block) and end < 5:
        row = block[end + 1]
        if PRICE.search(row) or NOT_A_PRODUCT.search(row) or is_bare_quantity(row):
            break
        end += 1
    return end


def find_option(block):
    """The row under the title that says which size, color or printer."""
    for row in block[1:4]:
        text = clean(row)
        letters = re.findall(r"[A-Za-z0-9]", PRINTER.sub("", text).replace("Series", ""))
        only_repeats = re.fullmatch(r"\W*(?:Hotend|SuperTack Series)\b.*", row)
        if (PRICE.search(row) and not text) or is_bare_quantity(row) or len(letters) < 3 or only_repeats:
            continue
        return "" if NOT_A_PRODUCT.search(row) or len(text) > 80 else text
    return ""


def describe(kind, name, title, option, text):
    if kind == "tool":
        return "For 2.85 mm filament" if "2.85" in text else ""
    detail = option
    if name and not option and normalize(title) != normalize(name):
        detail = title
    if kind == "nozzle":
        material = NOZZLE_MATERIAL.search(text)
        if material:
            detail = MATERIALS[material[0][0].lower()]
    if name and normalize(detail).startswith(normalize(name)):
        detail = re.sub(r"^\W+", "", detail[len(name) :])
    if name and normalize(detail) == normalize(name) + " series":
        detail = re.sub(r"(?i)\s*series$", "", detail)
    return detail


def listed_printers(kind, text):
    """The printer families a product says it's for, like "P2" or "H2". None means it doesn't say, or says all."""
    named = (re.sub(r"\s", "", printer).upper() for printer in PRINTER.findall(text))
    # An A1 mini isn't an A1, and an H3C and P3C aren't an H3 and P3
    families = {"AM" if "MINI" in name else name if name in ("H3C", "P3C") else name[:2] for name in named}
    if re.search(r"(?i)\bA1\s+series\b", text):  # but the series is both
        families |= {"A1", "AM"}
    universal = kind == "care" and re.search(r"(?i)universal|all printers", text)
    return [] if universal else sorted(families)
