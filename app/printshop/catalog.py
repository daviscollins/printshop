"""Bambu's official filament colors, from Bambu Studio's source."""

import json
import re

from .config import APP

CATALOG = json.loads((APP / "printshop" / "catalog.json").read_text())
BY_SKU = {color["sku"]: color for color in CATALOG}


def hex_color(value):
    """#RRGGBB from the ways Bambu writes a color (with or without # and transparency), or None."""
    value = str(value or "").strip().lstrip("#")
    if re.fullmatch(r"[0-9a-fA-F]{6}([0-9a-fA-F]{2})?", value):
        return "#" + value[:6].upper()
    return None


def hex_colors(values):
    return [color for color in map(hex_color, values) if color]


def find_color(filament_id, code, line, hexes):
    """The catalog entry for a spool. `code` is Bambu's "G00-K00": the filament id without GF, then the color code."""
    color_code = code.split("-", 1)[1] if code and "-" in code else None
    candidates = [c for c in CATALOG if c["id"] == filament_id]
    if not candidates:
        candidates = [c for c in CATALOG if c["line"].lower() == (line or "").lower()]
    if color_code:
        for color in candidates:
            if color["code"] == color_code:
                return color
    if hexes:
        for color in candidates:
            if [h.upper() for h in color["hex"]] == hexes:
                return color
    return None
