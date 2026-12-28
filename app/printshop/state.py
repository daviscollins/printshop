"""What /api/state sends: the whole page except the projects. web/src/types.ts describes it."""

import copy

from . import usage
from .config import LOCAL_HTTPS, PUBLIC_HOST

BOOKKEEPING = ("rfid", "seen", "bambu", "mount", "cloud_id", "gone")  # for syncing, not for the page
IDENTIFYING = ("sn",)  # a tool's serial number, never sent to anyone


class Shop:
    """Everything the page can ask for or change."""

    def __init__(self, library, accessories, order_import, printer, account, projects, care, auth, settings, setup):
        self.library, self.accessories, self.order_import = library, accessories, order_import
        self.printer, self.account, self.care = printer, account, care
        self.projects, self.auth, self.settings = projects, auth, settings
        self.setup = setup

    def state(self):
        with self.library.lock:
            data = copy.deepcopy(self.library.data)
            rev = self.library.rev
        parts = [{k: v for k, v in p.items() if k not in IDENTIFYING} for p in data.get("parts") or []]
        model = self.setup.model()
        printer = self.printer.view()
        loaded = fill_slots(printer, data)
        feeding = {slot["spool"] for unit in printer.get("units", []) for slot in unit["slots"] if slot["feeding"]}
        in_print = feeding | self.projects.prints.in_print() if printer.get("job") else set()
        return {
            "rev": rev,
            "low": data["low"],
            "settings": self.settings.view(),
            "spools": [view_spool(s, loaded.get(s["id"], ""), s["id"] in in_print) for s in data["spools"]],
            "parts": parts,
            "model": model,
            **({"found": found} if (found := self.setup.found()) else {}),
            "printer": printer,
            "cloud": self.account.view(),
            "care": self.printer.care_view(parts, model),
            "site": PUBLIC_HOST,
            "local_https": LOCAL_HTTPS,
        }

    def usage(self):
        """What /api/usage sends the owner. See usage.py."""
        settings = self.settings.view()
        with self.library.lock:
            spools = copy.deepcopy(self.library.data["spools"])
            by_hand = copy.deepcopy(self.library.data.get("used", []))
        history, log = self.care.all_history(), self.projects.prints.copy()
        files = self.projects.files_of(usage.join(history, log))
        found = usage.build(history, log, by_hand, spools, files, settings["kg_price"] if settings["cost"] else None)
        if not settings["cost"]:
            for line in found["lines"]:
                line["cost"] = None
        return found

    def guest_usage(self):
        """None if the owner keeps it to themselves, in which case nothing is worked out."""
        if self.settings.view()["hide_usage"]:
            return None
        return usage.for_guests(self.usage(), self.projects.guest_files([]).paths)

    def guest_state(self):
        """Without order numbers, prices, addresses and secret print names."""
        state = self.state()
        state.pop("found", None)
        for item in state["spools"] + state["parts"]:
            item |= {"note": "", "price": None, "link": ""}
        printer, job, longest = state["printer"], state["printer"].get("job"), state["care"]["longest"]
        if printer.get("error"):
            printer["error"] = "It may be off."
        if job and job["name"] not in self.projects.guest_files(state["spools"]).running_prints:
            job["name"] = ""
        if longest:
            longest["name"] = ""
        state["settings"] = {
            "cost": False,
            "kg_price": None,
            "edge_g": state["settings"]["edge_g"],
            "hide_usage": state["settings"]["hide_usage"],
        }
        state["cloud"] = {"status": "off", "error": "", "last": 0, "count": None}
        return state | {"guest": True}


def view_spool(spool, loaded, in_print=False):
    shown = {field: value for field, value in spool.items() if field not in BOOKKEEPING}
    shown = {"finished": "", "empty": ""} | shown
    return shown | {"loaded": loaded, "tagged": bool(spool["rfid"]), "in_print": in_print}


def fill_slots(printer, data):
    """Works out which spool is in each slot. Returns {spool id: the slot's label}."""
    loaded = {}
    for unit in printer.get("units", []):
        for slot in unit["slots"]:
            tag = slot.pop("rfid", "")
            spool_id = find_loaded(slot, tag, data) if slot["loaded"] else None
            label = unit["name"] if len(unit["slots"]) == 1 else f"{unit['name']} slot {slot['n']}"
            slot |= {"label": label, "spool": spool_id, "tagged": bool(tag)}
            if spool_id:
                loaded[spool_id] = label
    return loaded


def find_loaded(slot, tag, data):
    """By its tag, or else by what was picked here, or else by what Bambu's app says is in the slot."""
    if tag:
        return next((s["id"] for s in data["spools"] if s["rfid"] == tag), None)

    def is_mounted(spool):
        same_type = spool["type"].split("-")[0][:3] == slot["type"][:3]
        return spool.get("mount") == slot["id"] and not spool["rfid"] and same_type

    return data["slots"].get(slot["id"]) or next((s["id"] for s in data["spools"] if is_mounted(s)), None)
