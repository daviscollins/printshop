"""What /api/state sends: the whole page except the projects. web/src/types.ts describes it."""

import copy

from . import usage
from .config import LOCAL_HTTPS, PUBLIC_HOST
from .library import kind_of, slot_key
from .printers import FIRST_ID, maker

BOOKKEEPING = ("rfid", "seen", "bambu", "mount", "cloud_id", "gone", "seen_in")  # for syncing, not for the page
IDENTIFYING = ("sn",)  # a tool's serial number, never sent to anyone


class Shop:
    """Everything the page can ask for or change."""

    def __init__(self, library, accessories, order_import, printers, account, projects, care, auth, settings, setup, updates):
        self.library, self.accessories, self.order_import = library, accessories, order_import
        self.printers, self.account, self.care = printers, account, care
        self.projects, self.auth, self.settings = projects, auth, settings
        self.setup, self.updates = setup, updates

    def state(self):
        with self.library.lock:
            data = copy.deepcopy(self.library.data)
            rev = self.library.rev
        parts = [{k: v for k, v in p.items() if k not in IDENTIFYING} for p in data.get("parts") or []]
        listed = self.printers.listed()
        views = [follower.view() for _, follower in listed]
        return {
            "rev": rev,
            "low": data["low"],
            "settings": self.settings.view(),
            "spools": self.view_spools(data, listed, views),
            "looks": data.get("looks", {}),
            "parts": parts,
            "printers": self.view_printers(parts, listed, views),
            "cloud": self.account.view(),
            "site": PUBLIC_HOST,
            "local_https": LOCAL_HTTPS,
            "update": self.updates.state(),
        }

    def spools(self):
        """The spools as state() has them, without working out the rest."""
        with self.library.lock:
            data = copy.deepcopy(self.library.data)
        listed = self.printers.listed()
        return self.view_spools(data, listed, [follower.view() for _, follower in listed])

    def view_spools(self, data, listed, views):
        """Also fills in each slot of `views`, which are the printers' own, in the order of `listed`."""
        printers = [(entry["id"], entry["name"], view) for (entry, _), view in zip(listed, views)]
        loaded = fill_slots(printers, data, latest_places(listed, views))
        in_print = set()
        for printer, _, view in printers:
            if view.get("job"):
                slots = [slot for unit in view.get("units", []) for slot in unit["slots"]]
                in_print |= {slot["spool"] for slot in slots if slot["feeding"]} | self.projects.prints.in_print(printer)
        looks = data.get("looks", {})
        return [view_spool(s, loaded.get(s["id"]), s["id"] in in_print, looks.get(kind_of(s))) for s in data["spools"]]

    def view_printers(self, parts, listed, views):
        saved, log, models_seen, shown = [entry for entry, _ in listed], self.projects.prints.copy(), set(), []
        serials = self.serials(saved)
        for (entry, follower), view in zip(listed, views):
            printer, model = entry["id"], self.setup.model(entry["id"])
            strays = (() if model in models_seen else (model,)) + (("",) if not shown else ())
            models_seen.add(model)
            made = [p for p in log if maker(saved, p) == printer]
            others = [number for other, number in serials.items() if other != printer and number != serials[printer]]
            shown.append(
                {
                    "id": printer,
                    "name": entry["name"],
                    "model": model,
                    **({"found": found} if (found := self.setup.found(printer)) else {}),
                    "printer": view,
                    "last": self.projects.prints.last(printer),
                    "care": follower.care_view(parts, model, made, others, strays),
                }
            )
        return shown

    def serials(self, saved):
        """{printer: its serial number, or ""}, also of those that were removed, so their prints aren't another's."""
        gone = {entry["id"]: entry.get("serial", "") for entry in self.setup.printers.removed()}
        return gone | {entry["id"]: entry.get("serial") or entry.get("known", "") for entry in saved}

    def usage(self):
        """What /api/usage sends the owner. See usage.py."""
        settings = self.settings.view()
        with self.library.lock:
            spools = copy.deepcopy(self.library.data["spools"])
            by_hand = copy.deepcopy(self.library.data.get("used", []))
        history, log = self.care.all_history(), self.projects.prints.copy()
        serials = self.serials([entry for entry, _ in self.printers.listed()])
        files = self.projects.files_of(usage.join(history, log, serials))
        found = usage.build(history, log, by_hand, spools, files, settings["kg_price"] if settings["cost"] else None, serials)
        for line in found["lines"]:
            line["project"] = self.projects.project_of(line["file"])
            if not settings["cost"]:
                line["cost"] = None
        return found

    def guest_usage(self):
        """None if the owner keeps it to themselves, in which case nothing is worked out."""
        if self.settings.view()["hide_usage"]:
            return None
        return usage.for_guests(self.usage(), self.projects.guest_files([]).paths)

    def guest_state(self):
        """Without order numbers, prices, addresses, secret print names and what version this is."""
        state = self.state()
        del state["update"], state["looks"]  # each spool they see has its own
        for item in state["spools"] + state["parts"]:
            item |= {"note": "", "price": None, "link": ""}
        allowed = self.projects.guest_files(state["spools"]).running_prints
        for desk in state["printers"]:
            desk.pop("found", None)
            desk["care"].pop("known", None)
            if reading := desk["care"].get("reading"):
                desk["care"]["reading"] = {"at": reading["at"]}
            printer, job, longest = desk["printer"], desk["printer"].get("job"), desk["care"]["longest"]
            if printer.get("error"):
                printer["error"] = "It may be off."
            if job and job["name"] not in allowed:
                job["name"] = ""
            if longest:
                longest["name"] = ""
        state["settings"] = {
            "cost": False,
            "kg_price": None,
            "edge_g": state["settings"]["edge_g"],
            "hide_usage": state["settings"]["hide_usage"],
        }
        state["cloud"] = {"status": "off", "error": "", "last": 0, "count": None, "reading": False}
        return state | {"guest": True}


def view_spool(spool, loaded, in_print=False, look=None):
    """`loaded` is where it is, as (the slot's label, the printer), or None."""
    shown = {field: value for field, value in spool.items() if field not in BOOKKEEPING}
    shown = {"finished": "", "empty": ""} | shown
    label, printer = loaded or ("", "")
    if look:
        shown["look"] = look
    return shown | {"loaded": label, "loaded_in": printer, "tagged": bool(spool["rfid"]), "in_print": in_print}


def latest_places(listed, views):
    """
    {a tag: the printer it appeared in last}. One that's off goes on saying what it had, so after a spool is moved two
    printers may both say they have it.
    """
    latest = {}
    for (entry, follower), view in zip(listed, views) if len(listed) > 1 else ():
        for unit in view.get("units", []):
            for slot in unit["slots"]:
                tag = slot.get("rfid") if slot["loaded"] else ""
                since = follower.appeared.get(slot["id"], ("", 0))[1]
                if tag and since >= latest.get(tag, (0, ""))[0]:
                    latest[tag] = (since, entry["id"])
    return {tag: printer for tag, (_, printer) in latest.items()}


def fill_slots(printers, data, places):
    """Works out which spool is in each slot. Returns {spool id: (the slot's label, the printer)}."""
    loaded = {}
    for printer, name, view in printers:
        for unit in view.get("units", []):
            for slot in unit["slots"]:
                tag = slot.pop("rfid", "")
                is_here = slot["loaded"] and places.get(tag, printer) == printer
                spool_id = find_loaded(slot, tag, data, printer) if is_here else None
                label = unit["name"] if len(unit["slots"]) == 1 else f"{unit['name']} slot {slot['n']}"
                slot |= {"label": label, "spool": spool_id, "tagged": bool(tag)}
                if spool_id:
                    loaded[spool_id] = (f"{name}, {label}" if len(printers) > 1 else label, printer)
    return loaded


def find_loaded(slot, tag, data, printer=FIRST_ID):
    """By its tag, or else by what was picked here, or else by what Bambu's app says is in the slot."""
    if tag:
        return next((s["id"] for s in data["spools"] if s["rfid"] == tag), None)
    key = slot_key(printer, slot["id"])

    def is_mounted(spool):
        same_type = spool["type"].split("-")[0][:3] == slot["type"][:3]
        return spool.get("mount") == key and not spool["rfid"] and same_type

    return data["slots"].get(key) or next((s["id"] for s in data["spools"] if is_mounted(s)), None)
