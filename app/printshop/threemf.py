"""Reads what printshop shows about a 3MF: its picture, filaments and slicer settings."""

import hashlib
import html
import json
import re
import zipfile
from xml.etree import ElementTree

from .catalog import hex_color

MB = 2**20
PICTURES = (
    "Metadata/plate_1.png",
    "Auxiliaries/.thumbnails/thumbnail_middle.png",
    "Auxiliaries/.thumbnails/thumbnail_3mf.png",
)
MAIN_MODEL = "3D/3dmodel.model"
PROJECT_SETTINGS = "Metadata/project_settings.config"
MODEL_SETTINGS = "Metadata/model_settings.config"

# The settings worth comparing between versions: Bambu Studio's name, ours, and the unit ("?" for on or off)
SETTINGS = [
    ("layer_height", "Layer height", " mm"),
    ("wall_loops", "Walls", ""),
    ("sparse_infill_density", "Infill", ""),
    ("sparse_infill_pattern", "Infill pattern", ""),
    ("nozzle_temperature", "Nozzle", " °C"),
    ("nozzle_temperature_initial_layer", "First layer nozzle", " °C"),
    ("outer_wall_speed", "Outer wall speed", " mm/s"),
    ("inner_wall_speed", "Inner wall speed", " mm/s"),
    ("top_surface_speed", "Top surface speed", " mm/s"),
    ("overhang_1_4_speed", "Mild overhang speed", " mm/s"),
    ("overhang_4_4_speed", "Steep overhang speed", " mm/s"),
    ("outer_wall_acceleration", "Outer wall acceleration", " mm/s²"),
    ("additional_cooling_fan_speed", "Aux fan", "%"),
    ("enable_support", "Supports", "?"),
    ("support_type", "Support type", ""),
    ("support_threshold_angle", "Support angle", "°"),
    ("top_shell_layers", "Top layers", ""),
    ("bottom_shell_layers", "Bottom layers", ""),
    ("seam_position", "Seam", ""),
    ("wall_generator", "Wall style", ""),
    ("spiral_mode", "Vase mode", "?"),
    ("ironing_type", "Ironing", ""),
    ("brim_type", "Brim", ""),
    ("curr_bed_type", "Plate", ""),
    ("printer_model", "Printer", ""),
]


def first(value):
    """Settings hold either one value or a list with one for each filament."""
    if isinstance(value, list):
        value = value[0] if value else ""
    return "" if value is None else str(value)


class ThreeMF:
    """An open 3MF. Nothing in it is trusted: files over a sensible size are skipped."""

    def __init__(self, archive):
        self.archive = archive
        self.files = {f.filename: f for f in archive.infolist() if f.file_size < 900 * MB}

    def read(self, name, largest):
        """A file's contents, or None if it's missing or too big."""
        if name not in self.files or self.files[name].file_size >= largest:
            return None
        return self.archive.read(name)

    def models(self):
        return sorted(
            (f for n, f in self.files.items() if n.endswith(".model") and f.file_size),
            key=lambda f: f.filename,
        )

    def picture(self):
        for name in PICTURES:
            if name in self.files and 500 < self.files[name].file_size < 8 * MB:
                return self.archive.read(name)
        return None

    def geometry_fingerprint(self):
        """The same for two files with the same shapes, whatever their settings."""
        models = self.models()
        shapes = [f for f in models if f.filename.startswith("3D/Objects/")] or models
        return hashlib.sha1(repr([(f.CRC, f.file_size) for f in shapes]).encode()).hexdigest()[:12]

    def details(self):
        """Title, designer, license and profile title, as {name in lowercase: text}."""
        if MAIN_MODEL not in self.files:
            return {}
        with self.archive.open(MAIN_MODEL) as file:
            start = file.read(20000).decode("utf-8", "replace")
        found = re.findall(r'<metadata name="(Title|Designer|License|ProfileTitle)"[^>]*>([^<]{1,300})<', start)
        # MakerWorld escapes these twice
        return {name.lower(): html.unescape(html.unescape(value)).strip()[:160] for name, value in found}

    def is_painted(self):
        """Color painting is stored on the triangles, so this has to look through the models."""
        mark = b"paint_color="
        for model in self.models():
            with self.archive.open(model) as file:
                end = b""
                while chunk := file.read(MB):
                    if mark in end + chunk:
                        return True
                    end = chunk[-16:]
        return False

    def filaments_in_layers(self):
        """The filaments that color changes at a layer switch to."""
        used = set()
        for name in self.files:
            if "custom_gcode_per_layer" in name:
                text = (self.read(name, 5 * MB) or b"").decode("utf-8", "replace")
                used |= {int(n) for n in re.findall(r'extruder="(\d+)"', text)}
        return used


def read(path):
    with zipfile.ZipFile(path) as archive:
        file = ThreeMF(archive)
        settings = json.loads(file.read(PROJECT_SETTINGS, 20 * MB) or b"{}")
        objects, plates = read_objects(file.read(MODEL_SETTINGS, 40 * MB))

        used = {n for o in objects for n in o["filaments"]} | file.filaments_in_layers()
        if first(settings.get("enable_support")) == "1":
            support = (first(settings.get(k)) for k in ("support_filament", "support_interface_filament"))
            used |= {int(n) for n in support if n.isdigit()}
        used.discard(0)  # 0 means "whatever is loaded"
        if file.is_painted():
            used.clear()  # painting doesn't say which filaments it uses, so show them all

        names = {re.sub(r"(?i)\.(stl|step|stp|obj)(_\d+)?$", "", o["name"]) for o in objects if o["name"]}
        return {
            "plates": plates,
            "thumb": file.picture(),
            "filaments": read_filaments(settings, used),
            "settings": {key: first(settings[key])[:60] for key, _, _ in SETTINGS if key in settings},
            "meta": file.details(),
            "model": file.geometry_fingerprint(),
            "objects": len(objects),
            "names": sorted(names)[:12],
        }


def read_objects(config):
    """-> (objects, number of plates)"""
    if config is None:
        return [], 0
    root = ElementTree.fromstring(config)
    objects = []
    for element in root.findall("object"):
        numbers = [m.get("value") or "" for m in element.iter("metadata") if m.get("key") == "extruder"]
        name = next((m.get("value") for m in element.findall("metadata") if m.get("key") == "name"), "")
        objects.append({"name": name, "filaments": {int(n) for n in numbers if n.isdigit()}})
    return objects, len(root.findall("plate"))


def read_filaments(settings, used):
    """`used` holds the numbers of the filaments to include, counted from 1. Empty means all of them."""
    colors, names = settings.get("filament_colour") or [], settings.get("filament_settings_id") or []
    filaments = {}
    for i, color in enumerate(map(str, colors)):
        if used and i + 1 not in used:
            continue
        name = re.sub(r"\s*@.*$|\s*\(.*$", "", str(names[i]) if i < len(names) else "")
        filament = {
            "line": re.sub(r"^Bambu\s+", "", name),
            "bambu": name.startswith("Bambu "),
            "hex": hex_color(color) or color,
            "clear": len(color) == 9 and color[-2:].upper() != "FF",
        }
        filaments.setdefault((filament["line"], filament["hex"]), filament)
    return list(filaments.values())[:16]


def changes(old, new):
    """What's different in the newer file, as [what, before, after]."""
    found = []
    if old.get("model") and new.get("model") and old["model"] != new["model"]:
        found.append(["Model data", "", "changed"])
    before, after = old.get("settings") or {}, new.get("settings") or {}
    for key, label, unit in SETTINGS:
        if key in before and key in after and before[key] != after[key]:
            found.append([label, in_words(before[key], unit), in_words(after[key], unit)])
    materials = [sorted({f["line"] for f in info.get("filaments") or []}) for info in (old, new)]
    if all(materials) and materials[0] != materials[1]:
        found.append(["Filament", *(" and ".join(lines) for lines in materials)])
    return found


def in_words(value, unit):
    if unit == "?":
        return "on" if value == "1" else "off"
    return value.replace("_", " ") + (unit if re.fullmatch(r"[\d.]+", value) else "")
