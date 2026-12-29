"""Everything that isn't filament: the printer, AMS units, plates, hotends and spares. Kept in the library's file."""

import copy
import re
import time
from collections import Counter

from . import models, tool_items
from .common import check_link, log, new_id, number, text, today
from .in_use import ams_model, free, put_on, save_uses, take_off, trim, used, uses
from .printers import FIRST_ID

KINDS = ("gear", "plate", "nozzle", "tool", "care", "other")
STATES = ("here", "ordered", "wishlist")
SURFACES = ("smooth", "textured", "holographic")
MATERIALS = {  # word to look for in a name: material
    "harden": "Hardened steel",
    "stainless": "Stainless steel",
    "brass": "Brass",
    "tungsten": "Tungsten carbide",
    "diamond": "Diamond",
    "ruby": "Ruby",
}
SIZE_IN_NAME = r"[01]\.\d{1,2}"
TOOL_FIELDS = ("position", "for_thick", "hours", "sn")

def new_part(**fields):
    part = {
        "id": new_id(),
        "kind": "other",
        "name": "",
        "detail": "",
        "size": "",
        "material": "",
        "surface": "",
        "finish": "",
        "qty": 1,
        "low": None,
        "state": "here",
        "on": False,
        "place": "",
        "link": "",
        "price": None,
        "note": "",
        "added": today(),
    }
    return part | fields


def fits_of(part):
    """The model a hotend fits. One saved before there were models fits the first."""
    return part.get("fits") or models.FIRST


def differs_by_printer(part):
    """Whether a part records which printer it's for: hotends, tools, and spares that aren't the same on every one."""
    return part["kind"] in ("nozzle", "tool") or (part["kind"] == "care" and part["name"] in models.SPECIFIC_SPARES)


def bed_of(part):
    """The size of bed a plate is for. One saved before there were sizes is 256 mm."""
    return str(part.get("bed") or "256")


def fits_model(part, model):
    """Whether a part is for a model, by what the owner said or else what's recorded. True if neither says."""
    if part.get("for_models"):
        return model in part["for_models"]
    if model not in models.MODELS:
        return True
    if part["kind"] == "nozzle":
        return fits_of(part) == models.MODELS[model].hotends
    if part["kind"] == "plate":
        return bed_of(part) == str(models.bed_of(model))
    return part.get("fits") in (None, "", model)


def stamp(part, model):
    """Records what a part is for: a hotend's group, a spare's printer and a plate's size."""
    if not model or (part["kind"] == "tool" and not models.tools_of(model)):
        return part
    if differs_by_printer(part):
        part["fits"] = models.MODELS[model].hotends if part["kind"] == "nozzle" else model
    elif part["kind"] == "plate" and models.bed_of(model) != 256:
        part["bed"] = str(models.bed_of(model))
    return part


def printer_model(name):
    """Which printer something is by its name, or "" if it isn't one that's supported."""
    # Whole names only: "A1" is not found in "A1 mini"
    for model in sorted(models.MODELS, key=len, reverse=True):
        pattern = model.replace(" ", r"\s*")
        if re.search(rf"(?i)(?<![a-z0-9]){pattern}(?![a-z0-9]|\s*mini)", name):
            return model
    return ""


def identity(part, by_owner=True):
    """
    Two parts with the same identity are the same product. The models the owner said it's for count too, unless
    `by_owner` is off: what an order adds hasn't been given any.
    """
    if part.get("kind") == "tool":  # the printer says what it's made of, and an order may not
        return "tool", part["name"].lower(), part.get("size"), part.get("fits") or "", bool(part.get("for_thick"))
    fields = ("kind", "name", "detail", "size", "material", "surface", "finish")
    known = tuple(re.sub(r"[^a-z0-9.]+", " ", str(part.get(f) or "").lower()).strip() for f in fields)
    fits = fits_of(part) if part.get("kind") == "nozzle" else ""
    bed = bed_of(part) if part.get("kind") == "plate" else ""
    return known + (fits, bed, tuple(part.get("for_models") or ()) if by_owner else ())


def grants(part, wish):
    """Whether a part from an order is what was wished for. An order can describe it in more words."""
    if wish["state"] != "wishlist":
        return False
    if part["kind"] == "tool":
        return identity(part) == identity(wish)
    if any(part[f].lower() != wish[f].lower() for f in ("kind", "name", "size", "material")):
        return False
    if part["kind"] == "plate" and bed_of(part) != bed_of(wish):
        return False
    # The name of a holographic plate doesn't say which pattern it has
    words = f"{part['name']} {part['detail']} {part['finish']}".lower()
    return wish["surface"] != "holographic" or wish["finish"].lower() in words


def fill_in(part):
    """Works out a nozzle's size and material, or a plate's surface, from the name on an order."""
    for field in ("size", "material", "surface", "finish"):
        part.setdefault(field, "")
    words = f"{part['name']} {part['detail']}"
    if part["kind"] == "nozzle":
        fill_in_nozzle(part, words)
    elif part["kind"] == "tool":
        fill_in_nozzle(part, words)
        part["for_thick"] = bool(part.get("for_thick")) or "2.85" in words
    elif part["kind"] == "plate" and not part["surface"]:
        fill_in_plate(part, words.lower())
    return part


def fill_in_nozzle(part, words):
    size = re.search(rf"(?<![\d.])({SIZE_IN_NAME})(?!\d)", words)
    part["size"] = part["size"] or (size[1] if size else "")
    bare_name = re.sub(rf"(?i)^\s*{SIZE_IN_NAME}\s*mm\s+", "", part["name"])
    if bare_name:
        part["name"] = bare_name[0].upper() + bare_name[1:]
    named = (material for word, material in MATERIALS.items() if word in words.lower())
    part["material"] = part["material"] or next(named, "")
    if part["material"] and part["detail"].lower() == part["material"].lower():
        part["detail"] = ""


def fill_in_plate(part, words):
    if re.search(r"holo|starry|rainbow|effect", words):
        part["surface"] = "holographic"
    elif "textur" in words:
        part["surface"] = "textured"
        if "dual" in words:
            part["finish"] = part["finish"] or "Dual-texture"
    elif "smooth" in words:
        part["surface"] = "smooth"


def apply_edit(part, body):
    for field, length in (("name", 80), ("detail", 80), ("place", 60), ("link", 500), ("note", 1000)):
        if field in body:
            part[field] = text(body[field], length)
    if not part["name"]:
        raise ValueError("Give it a name")
    check_link(part["link"])
    if body.get("kind") in KINDS:
        part["kind"] = body["kind"]
    if body.get("state") in STATES:
        part["state"] = body["state"]
    for field in ("qty", "low", "price"):
        if field in body:
            part[field] = count_or_price(field, body[field])
    if part["kind"] == "tool":
        part["qty"], part["low"] = 1, None
    if "for_models" in body:
        edit_models(part, body["for_models"])
    edit_nozzle_fields(part, body)
    edit_plate_fields(part, body)
    edit_tool_fields(part, body)


def edit_models(part, chosen):
    """The models the owner says it's for. With none, printshop works it out."""
    if chosen and not (isinstance(chosen, list) and all(isinstance(m, str) and m in models.MODELS for m in chosen)):
        raise ValueError("Pick the printers it's for")
    part.pop("for_models", None)
    if chosen:
        part["for_models"] = [model for model in models.MODELS if model in chosen]


def count_or_price(field, given):
    value = number(given)
    if given not in (None, "") and (value is None or not 0 <= value <= 99999):
        raise ValueError("Counts and prices need to be positive numbers")
    if field == "price":
        return value
    if value is None:
        return None if field == "low" else 0
    return int(value)


def edit_nozzle_fields(part, body):
    if part["kind"] not in ("nozzle", "tool"):
        part["size"] = part["material"] = ""
        if not differs_by_printer(part):
            part.pop("fits", None)
        return
    if body.get("fits") in models.MODELS:
        part["fits"] = body["fits"]
    if "size" in body:
        size = number(body["size"])
        if size is None or not 0.1 <= size <= 2:
            raise ValueError("Pick the nozzle's size")
        part["size"] = f"{size:g}"
    if "material" in body:
        if body["material"] not in (*MATERIALS.values(), "Other"):
            raise ValueError("Pick what the nozzle is made of")
        part["material"] = body["material"]


def edit_plate_fields(part, body):
    if part["kind"] != "plate":
        part["surface"] = part["finish"] = ""
        return
    if "surface" in body:
        part["surface"] = body["surface"] if body["surface"] in SURFACES else ""
    if "finish" in body:
        part["finish"] = text(body["finish"], 120)
    if part["surface"] not in ("textured", "holographic"):
        part["finish"] = ""


def edit_tool_fields(part, body):
    if part["kind"] != "tool":
        for field in TOOL_FIELDS:
            part.pop(field, None)
        return
    if "for_thick" in body:
        part["for_thick"] = bool(body["for_thick"])
    if body.get("position"):
        position = number(body["position"])
        if position not in range(1, (models.tools_of(part.get("fits")) or 9) + 1):
            raise ValueError("Pick one of the printer's positions")
        part["position"] = int(position)


class Accessories:
    """The `parts` list in the library's data. Uses the library's lock."""

    def __init__(self, library):
        self.library = library
        self.lock = library.lock
        self.model = lambda: ""  # set to what says which model a printer is, the first unless one is given
        self.models = lambda: [self.model()]  # set to what says those of all printers
        self.tool_hours = {}  # {printer: {position: the last hours reported}}

    @property
    def parts(self):
        return self.library.data.setdefault("parts", [])

    def model_of(self, printer):
        return self.model() if printer == FIRST_ID else self.model(printer)

    def kept(self, printer):
        """What's kept for each printer: `connected`, `tools_seen` and `models_used`. The first one's is at the top."""
        data = self.library.data
        return data if printer == FIRST_ID else data.setdefault("by_printer", {}).setdefault(printer, {})

    def find(self, part_id):
        return next((p for p in self.parts if p["id"] == part_id), None)

    def require(self, body):
        part = self.find(body.get("id"))
        if not part:
            raise ValueError("That accessory no longer exists")
        return part

    def stock(self, part):
        """Adds a part, together with any the same that's already there. Tools stay apart."""
        if part["kind"] == "tool":
            self.parts.extend(tool_items.one_each(part))
            return part
        chosen = "for_models" in part
        wanted = identity(part, chosen)
        same = next((p for p in self.parts if p["state"] == part["state"] and identity(p, chosen) == wanted), None)
        if not same:
            self.parts.append(part)
            return part
        together = Counter(uses(same)) + Counter(uses(part))
        same["qty"] += part["qty"]
        save_uses(same, together)
        if part.get("on_at"):
            same["on_at"] = part["on_at"]
        for field in ("place", "link"):
            same[field] = same[field] or part[field]
        if part["price"] is not None:
            same["price"] = part["price"]
        if part["note"] and part["note"] not in same["note"]:
            same["note"] = f"{same['note']}\n{part['note']}".strip()[:1000]
        return same

    def grant_wishes(self, part):
        """Takes what was bought off the wishlist, and keeps what was written down about it. -> how many"""
        left = part["qty"]
        for wish in [w for w in self.parts if grants(part, w)]:
            granted = min(left, wish["qty"])
            if not granted:
                continue
            left -= granted
            wish["qty"] -= granted
            for field in ("place", "link"):
                part[field] = part[field] or wish[field]
            if not wish["qty"]:
                part["note"] = "\n".join(filter(None, (part["note"], wish["note"])))[:1000]
                self.parts.remove(wish)
        return part["qty"] - left

    def edit(self, body, printer=FIRST_ID):
        """Adds a part, or changes the one with the given id. Whether it's `on`, and where, is about one printer."""
        with self.lock:
            old = self.require(body) if body.get("id") else None
            self.count_hotends()
            part = copy.deepcopy(old) if old else new_part()
            before = used(part, printer)
            apply_edit(part, body)
            if body.get("on") and not before and (not old or self.takes(part, printer)):
                put_on(part, printer)
            elif "on" in body and not body["on"]:
                take_off(part, printer)
            trim(part, printer)
            if part["kind"] == "nozzle" and used(part, printer) and not before:
                part["on_at"] = time.time()
            if old and old.get("position") and part["on"] and not used(part, printer):
                part["position"] = old["position"]  # in another printer's rack, which isn't what was edited
            if body.get("on"):
                part.pop("was_on", None)  # put on by hand
            if not old and not part.get("fits") and not part.get("bed"):
                stamp(part, self.model_of(printer))
            if part["kind"] == "tool":
                self.place_tool(part, "position" in body, printer)
            if old and old["state"] == part["state"]:
                self.parts[self.parts.index(old)] = part
            elif old:  # a wish that was ordered joins any that are on the way already
                self.parts.remove(old)
                part = self.stock(part)
            else:
                part = self.stock(part)
            self.fit_to_printer(part, printer)
            self.take_off_others(part, printer)
            tool_items.forget_hours(self.parts)
            self.count_hotends()
            self.library.save()
            return {"id": part["id"]}

    def place_tool(self, part, chosen, printer):
        """
        Gives a tool that goes on the lowest free position, or the one that was `chosen`, whose tool comes off. A
        tool of another model stays off.
        """
        model = self.model_of(printer)
        if part.get("fits") != model:
            take_off(part, printer)
        if not used(part, printer):
            if not part["on"] and not part.get("was_on"):
                part.pop("position", None)
            return
        taken = {at: p for at, p in tool_items.in_rack(self.parts, printer).items() if p["id"] != part["id"]}
        if not part.get("position") or (part["position"] in taken and not chosen):
            count = models.tools_of(model)
            part["position"] = tool_items.lowest_free(taken, count)
            if not part["position"]:
                raise ValueError(f"All {count} slots are taken. Pick the one it goes in.")
        elif other := taken.get(part["position"]):
            take_off(other, printer)
            other.pop("position")

    def follow_tools(self, model, found, printer=FIRST_ID):
        """Keeps up with the tools in a printer's rack. `found` is from tools.fitted(), of a printer at rest."""
        with self.lock:
            if model != self.model_of(printer):  # it was changed since the report
                return
            seen = self.kept(printer).setdefault("tools_seen", {})
            if tool_items.follow(self.parts, model, seen, found, self.tool_hours.get(printer, {}), new_part, printer):
                self.library.save()
            self.tool_hours[printer] = {tool["n"]: tool["hours"] for tool in found}

    def takes(self, part, printer):
        """Whether a printer can use a part at all. If not, the one that has it keeps it."""
        model = self.model_of(printer)
        if not model:
            return True
        if part["kind"] == "gear":
            return (ams_model(part["name"]) or None) in (None, *models.MODELS[model].ams)
        if part["kind"] == "nozzle":  # with a rack of tools, one is only on as part of a tool
            return not models.tools_of(model)
        if part["kind"] == "plate":
            return bed_of(part) == str(models.bed_of(model))
        return part["kind"] != "tool" or part.get("fits") == model

    def fit_to_printer(self, part, printer):
        """
        An AMS the printer can't take is in storage, and a plate of another size off it, however they were added. An
        AMS it can take unplugs the other sort.
        """
        model = self.model_of(printer)
        if not model or not used(part, printer):
            return
        if part["kind"] == "plate" and bed_of(part) != str(models.bed_of(model)):
            take_off(part, printer)
        kind = ams_model(part["name"]) if part["kind"] == "gear" else None
        if not kind:
            return
        if kind in models.MODELS[model].ams:
            self.unplug_the_other_sort(kind, printer)
        else:
            take_off(part, printer)

    def swap_printer(self, model, before="", printer=FIRST_ID):
        """
        On a change of model: the other model's printer, plate and hotend are kept, no longer in use. This one's
        are used again, or else added, with the plate and hotend it comes with. Nothing is deleted, and nothing the
        owner's other printers use is touched.
        """
        with self.lock:
            self.count_hotends()
            printers = [p for p in self.parts if p["kind"] == "gear" and ams_model(p["name"]) is None]
            for part in printers:
                named = printer_model(part["name"])
                if named != model and used(part, printer):  # one whose name gives no model goes too
                    take_off(part, printer)
                    if named or before:
                        part["was_on"] = named or before
            there = [p for p in printers if p["state"] == "here" and (free(p) or used(p, printer))]
            mine = [p for p in there if printer_model(p["name"]) == model]
            mine += [p for p in there if not printer_model(p["name"]) and p.get("was_on") == model]
            if mine:
                put_on(mine[0], printer)
                mine[0].pop("was_on", None)
            else:
                self.stock(put_on(new_part(kind="gear", name=f"Bambu Lab {model}"), printer))
            self.swap_fitted(model, before, printer)
            self.fit_hotends(model, printer, before=before)
            self.swap_units(model, before, printer)
            self.count_hotends()
            self.library.save()

    def put_away(self, printer):
        """The printer was removed. What it used stays, in use nowhere, and is remembered in case it's added again."""
        with self.lock:
            for part in self.parts:
                if count := used(part, printer):
                    take_off(part, printer)
                    part["was_with"] = part.get("was_with", {}) | {printer: count}
            for field in ("connected", "tools_seen"):  # what it reports when it's back is all news
                self.kept(printer).pop(field, None)
            self.tool_hours.pop(printer, None)
            self.count_hotends()
            self.library.save()

    def take_back(self, printer):
        """A removed printer is back, and gets what it had that nothing else uses by now."""
        with self.lock:
            for part in self.parts:
                was_with = part.get("was_with") or {}
                count = was_with.pop(printer, 0)
                if not was_with:
                    part.pop("was_with", None)
                if part["state"] == "here" and (count := min(count, free(part))):
                    put_on(part, printer, count)
            self.count_hotends()
            self.library.save()

    @staticmethod
    def comes_back(part, before, printer):
        """Whether a printer may use something set aside by a change of model. A new one brings its own."""
        return bool(before or printer == FIRST_ID) and part["state"] == "here" and free(part) > 0

    def swap_units(self, model, before, printer):
        """
        AMS units the new printer can't take go to storage, and come back with the one they were on. So do any it
        doesn't need, having its own: one that's plugged in is set up again when the printer reports it.
        """
        found = models.MODELS[model]
        takes = () if found.own_ams and before != model else found.ams
        units = [(p, ams_model(p["name"])) for p in self.parts if p["kind"] == "gear"]
        units = [(part, kind) for part, kind in units if kind]
        for part, kind in units:
            if before and used(part, printer) and kind not in takes:
                take_off(part, printer)
                part["was_on"] = before
        for part, kind in units:
            if part.get("was_on") == model and self.comes_back(part, before, printer):
                put_on(part, printer)
                del part["was_on"]
                self.unplug_the_other_sort(kind, printer)
        if before and before != model:
            for field in ("connected", "tools_seen"):  # the new printer's report is all news
                self.kept(printer).pop(field, None)
            self.tool_hours.pop(printer, None)

    def swap_fitted(self, model, before, printer):
        """The plate, and the hotend or tools, which go by printer."""
        fitted = [p for p in self.parts if p["kind"] in ("plate", "nozzle", "tool")]
        group = models.MODELS[model].hotends
        if before and before != model:
            for part in fitted:
                shared = part["kind"] == "nozzle" and fits_of(part) == group  # it stays where it is
                if used(part, printer) and not shared:
                    take_off(part, printer)
                    part["was_on"] = before
            tool_items.forget_hours(self.parts)

        def was_its(part):
            was = part.get("was_on")
            return was == model or (part["kind"] == "nozzle" and was in models.MODELS and fits_of(part) == group)

        for part in fitted:
            if was_its(part) and self.comes_back(part, before, printer):
                put_on(part, printer)
                del part["was_on"]
        # Stock parts are for a printer used for the first time: one since removed or used up stays off
        seen = self.kept(printer).setdefault("models_used", [])
        first = model not in seen
        seen += [m for m in (before, model) if m and m not in seen]
        there = {p["kind"] for p in self.parts if used(p, printer)}
        for stock in models.MODELS[model].stock if first else ():
            if stock["kind"] not in there:
                self.add_stock(fill_in(stamp(new_part(**stock, note=f"Came with the {model}."), model)), printer)

    def add_stock(self, part, printer):
        """
        Puts on what comes with a printer. The first one's is listed by itself, not counted with one like it: that
        belongs to the model before. Another printer uses a spare that's there already, or else counts with the others.
        """
        if printer == FIRST_ID or part["kind"] == "tool":
            return self.parts.append(put_on(part, printer))
        wanted = identity(part)
        spare = next((p for p in self.parts if p["state"] == "here" and identity(p) == wanted and free(p)), None)
        if spare:
            put_on(spare, printer)
        else:
            self.stock(put_on(part, printer))

    def pick_ams(self, ams, before="", printer=FIRST_ID):
        """Lists the AMS picked in setup as set up. One picked before is kept, no longer set up."""
        with self.lock:
            units = [p for p in self.parts if p["kind"] == "gear" and p["state"] == "here" and p["qty"]]
            for part in units:
                if before and ams_model(part["name"]) == before:
                    take_off(part, printer)
            mine = [p for p in units if ams_model(p["name"]) == ams]
            has = next((p for p in mine if used(p, printer) or self.unplugged(p, printer)), None)
            coming = [p for p in self.parts if p["kind"] == "gear" and p["state"] != "here" and ams_model(p["name"]) == ams]
            if has:
                if not used(has, printer):
                    self.plug_in(has, printer, None)
            elif coming:  # it was on the way or wished for, so it has come
                part = min(coming, key=lambda p: p["state"] != "ordered")
                part["qty"] -= 1
                if part["qty"] <= 0:
                    self.parts.remove(part)
                self.stock(put_on(part | {"id": new_id(), "state": "here", "qty": 1}, printer))
            else:
                self.stock(put_on(new_part(kind="gear", name=ams), printer))
            self.unplug_the_other_sort(ams, printer)
            self.library.save()

    def unplugged(self, part, printer):
        """
        How many of an AMS this printer could have: those in storage, and those another is listed as using but
        doesn't report. An AMS that was moved over is one of these.
        """
        return free(part) + sum(self.not_reported(part, other) for other in uses(part) if other != printer)

    def not_reported(self, part, printer):
        reported = self.kept(printer).get("connected")
        kind = ams_model(part["name"])
        return max(0, used(part, printer) - reported.get(kind, 0)) if kind and reported else 0

    def plug_in(self, part, printer, count):
        """Has the printer use `count` of an AMS, first of those no other one reports."""
        short = (count or 1) - used(part, printer) - free(part)
        for other in list(uses(part)):
            if short > 0 and other != printer and (loose := min(short, self.not_reported(part, other))):
                counts = uses(part)
                save_uses(part, counts | {other: counts[other] - loose})
                short -= loose
        put_on(part, printer, count)

    def unplug_the_other_sort(self, ams, printer):
        """A printer takes an AMS lite or boxed units, never both."""
        for part in self.parts:
            kind = ams_model(part["name"]) if part["kind"] == "gear" else None
            if kind and (kind == models.AMS_LITE) != (ams == models.AMS_LITE):
                take_off(part, printer)

    def take_off_others(self, part, printer):
        """A printer holds one plate, and a hotend to each nozzle."""
        if not used(part, printer):
            return
        if part["kind"] == "plate":
            for other in self.parts:
                if other is not part and other["kind"] == "plate":
                    take_off(other, printer)
        elif part["kind"] == "nozzle":
            self.fit_hotends(self.model_of(printer), printer, keep=part)

    def fit_hotends(self, model, printer, keep=None, before=""):
        """
        Takes off hotends there's no nozzle for, the one on longest first, and any of another size than the newest:
        Bambu prints with two of one size only. On a change of printer they're set aside for the one they were on.
        """
        # With a rack of tools, a hotend is only on as part of a tool
        room = 0 if models.tools_of(model) else len(models.nozzles_of(model)) or 1
        on = [p for p in self.parts if p["kind"] == "nozzle" and used(p, printer)]
        on.sort(key=lambda p: (p is keep, p.get("on_at", 0)), reverse=True)
        size = next((p["size"] for p in on if p["size"]), "")
        fitting = [p for p in on if p["size"] in ("", size)][:room]
        for part in [p for p in on if p not in fitting]:
            take_off(part, printer)
            if before and before != model:
                part["was_on"] = before

    def count_hotends(self):
        """
        One kind of hotend fills both of a printer's two nozzles, if there are enough. How many that is changes with
        how many there are, so it's worked out before and after each change.
        """
        hotends = [p for p in self.parts if p["kind"] == "nozzle" and p["on"]]
        for printer in {printer for part in hotends for printer in uses(part)}:
            on = [p for p in hotends if used(p, printer)]
            both = len(on) == 1 and len(models.nozzles_of(self.model_of(printer))) > 1
            for part in on:
                counts = uses(part)
                counts[printer] = 1 + bool(both and part["qty"] - sum(counts.values()) + counts[printer] > 1)
                save_uses(part, counts)

    def connected(self, found, printer=FIRST_ID):
        """
        Keeps up with the AMS units a printer reports. Only one that wasn't connected before changes anything,
        so putting one in storage or deleting it here isn't undone by the next report.
        """
        now = {model: count for model, count in Counter(found).items() if model}
        with self.lock:
            before = self.kept(printer).get("connected") or {}
            if now == before:
                return
            for model, count in now.items():
                if count > before.get(model, 0):
                    self.set_up(model, count, printer)
                    self.unplug_the_other_sort(model, printer)
            self.kept(printer)["connected"] = now
            self.library.save()

    def set_up(self, model, count, printer):
        """
        Makes sure a printer has `count` of an AMS set up: from storage or a printer that no longer reports it, then
        what was on the way or wished for, then new.
        """
        units = [p for p in self.parts if p["kind"] == "gear" and ams_model(p["name"]) in (model, "")]
        missing = count - sum(used(p, printer) for p in units if p["state"] == "here")
        for part in units:
            taken = min(missing, self.unplugged(part, printer)) if part["state"] == "here" else 0
            if taken > 0:
                self.plug_in(part, printer, used(part, printer) + taken)
                missing -= taken
        for state in ("ordered", "wishlist"):
            for part in units:
                taken = min(missing, part["qty"])
                if part["state"] != state or taken <= 0:
                    continue
                part["qty"] -= taken
                if not part["qty"]:
                    self.parts.remove(part)
                self.stock(put_on(part | {"id": new_id(), "state": "here", "qty": taken}, printer))
                missing -= taken
        if missing > 0:
            note = f"Found on the printer, {today()}."
            self.stock(put_on(new_part(kind="gear", name=model, qty=missing, note=note), printer))
            log(f"accessories: found {missing} new {model} on the printer")

    def use(self, body, printer=FIRST_ID):
        with self.lock:
            part = self.require(body)
            self.count_hotends()
            part["qty"] = max(0, part["qty"] - 1)
            trim(part, printer)
            self.count_hotends()
            self.library.save()
            return {"qty": part["qty"]}

    def delete(self, body):
        with self.lock:
            part = self.require(body)
            self.parts.remove(part)
            self.library.save()
            return {"qty": part["qty"]}

    def arrived(self, body):
        """One part has come, even off the wishlist, or everything on the way if no id is given."""
        with self.lock:
            wanted = body.get("id")
            if wanted:
                arrived = [p for p in self.parts if p["id"] == wanted and p["state"] != "here"]
            else:
                arrived = [p for p in self.parts if p["state"] == "ordered"]
            for part in arrived:
                self.parts.remove(part)
                self.stock(part | {"state": "here"})
            self.library.save()
            return {"arrived": sum(p["qty"] for p in arrived)}

    def add_starter_kit(self, _body, printer=FIRST_ID):
        """What came in a printer's box. Setup asks about the AMS, and the printer reports it."""
        with self.lock:
            name = self.model_of(printer) or models.FIRST
            if any(p["kind"] in ("care", "other") and fits_model(p, name) for p in self.parts):
                raise ValueError("The board already has things on it")
            model = models.MODELS[name]
            box = [{"kind": "gear", "name": f"Bambu Lab {name}"}, *model.stock]
            lite = any(p["kind"] == "gear" and ams_model(p["name"]) == models.AMS_LITE for p in self.parts if used(p, printer) or not p["on"])
            spares = model.spares + (model.lite_spares if lite else ())
            box += [{"kind": "care", "name": spare, "qty": qty} for spare, qty in Counter(spares).items()]
            added = 0
            has_tools = any(p["kind"] == "tool" and p.get("fits") == name and (used(p, printer) or not p["on"]) for p in self.parts)
            for item in box:
                if item["kind"] == "tool" and has_tools:  # the printer has reported them already
                    continue
                part = fill_in(stamp(new_part(**item, note=f"Came with the {name}."), name))
                same = [p for p in self.parts if identity(p)[:2] == identity(part)[:2]]
                if part["kind"] != "tool" and any(used(p, printer) or item["kind"] == "gear" for p in same):
                    continue
                if part["kind"] == "care":
                    self.parts.append(part)
                else:
                    self.add_stock(part, printer)
                added += 1
            self.library.save()
            return {"added": added}

    def owned(self, kind, name, detail, size, fits="", bed=""):
        """How many of a product are here and on the way."""
        wanted = fill_in({"kind": kind, "name": name, "detail": detail, "size": size, "fits": fits, "bed": bed})
        with self.lock:
            same = [p for p in self.parts if identity(p, False) == identity(wanted, False)]
        return {
            "have": sum(p["qty"] for p in same if p["state"] == "here"),
            "coming": sum(p["qty"] for p in same if p["state"] == "ordered"),
        }
