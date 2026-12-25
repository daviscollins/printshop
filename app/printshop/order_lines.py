"""What orders.py and order_parts.py both look for in a line of an order: prices, quantities, sizes and codes."""

import re

from .catalog import CATALOG

LINES = sorted({color["line"] for color in CATALOG}, key=len, reverse=True)
LINE_NAMES = {line.lower(): line for line in LINES}
LINE = re.compile(rf"(?<![\w-])({'|'.join(map(re.escape, LINES))})(?![\w+-])", re.IGNORECASE)

# Bambu's 5-digit color codes, "(30105)". Letters stand in for digits a screenshot reading got wrong.
COLOR_CODES = re.compile(r"[(\[{]\s*([0-9OoIl|]{5}(?:[\s,/&+]+[0-9OoIl|]{5})*)\s*[)\]}]?")
# "1 kg", or "250 g*4" for a pack
SIZE = re.compile(r"(?<![\d.])(\d+(?:\.\d+)?)\s*(kg|g)\b(?:\s?\*\s?(\d{1,2}))?", re.IGNORECASE)
PRICE = re.compile(r"(?:US\s?)?[$€£]\s?\d[\d,.]*|\b\d[\d,]*\.\d\d\s?(?:USD|EUR|GBP|CAD)\b", re.IGNORECASE)
QUANTITIES = [
    re.compile(pattern, re.IGNORECASE)
    for pattern in (
        r"\b(?:qty|quantity)\s*[:.]?\s*[x×]?\s*(\d{1,2})\b",  # Qty: 2
        r"(?<![\w*])[x×✕]\s?(\d{1,2})(?![\d.]|\s*(?:mm|cm|kg|g)\b)",  # x2
        r"(?<![\w.$€£*/-])(\d{1,2})\s?[x×✕](?![\w])",  # 2x
    )
]


def normalize(text):
    return re.sub(r"[^a-z0-9]+", " ", text.lower()).strip()


def line_in(row):
    """The filament line a row names, like "PETG Basic"."""
    match = LINE.search(row)
    return LINE_NAMES[match[1].lower()] if match else None


def quantity_in(rows):
    for pattern in QUANTITIES:
        for row in rows:
            match = pattern.search(SIZE.sub(" ", row))
            if match and 1 <= int(match[1]) <= 99:
                return int(match[1])
    return None


def is_bare_quantity(row):
    """A number in a row of its own, like the badge on a product picture."""
    return bool(re.fullmatch(r"\d{1,2}", row)) and int(row) >= 1


def bare_quantity(rows):
    """The only bare number in the rows, or None if there are none or several."""
    numbers = [int(row) for row in rows if is_bare_quantity(row)]
    return numbers[0] if len(numbers) == 1 else None
