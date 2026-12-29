"""What the owner chose in the Settings dialog, in data/settings.json. setup.sh writes the first one."""

import threading

from .common import number, read_json, write_json

EDGE = 30  # grams


class Settings:
    def __init__(self, folder):
        self.file = folder / "settings.json"
        self.lock = threading.Lock()

    def view(self):
        try:
            saved = read_json(self.file)
        except ValueError:  # edited by hand
            saved = None
        saved = saved if isinstance(saved, dict) else {}
        return {
            "cost": saved.get("cost") is True,  # show what each print cost
            "kg_price": number(saved.get("kg_price")),  # for spools without a price of their own
            "edge_g": max(0, number(saved.get("edge_g"), EDGE)),  # a spool with this much left or less gets nervous
            "hide_usage": saved.get("hide_usage") is True,  # guests get no usage figures
            "check_updates": saved.get("check_updates") is not False,  # look for a new release once a day
        }

    def edit(self, body):
        with self.lock:
            settings = self.view()
            if "cost" in body:
                settings["cost"] = body["cost"] is True
            if "kg_price" in body:
                given = body["kg_price"]
                price = number(given)
                if given not in (None, "") and (price is None or not 0 <= price <= 99999):
                    raise ValueError("The price needs to be a positive number")
                settings["kg_price"] = price
            if "hide_usage" in body:
                settings["hide_usage"] = body["hide_usage"] is True
            if "check_updates" in body:
                settings["check_updates"] = body["check_updates"] is True
            if "edge_g" in body:
                edge = number(body["edge_g"])
                if edge is None or not 0 <= edge <= 10000:
                    raise ValueError("Enter a weight in grams")
                settings["edge_g"] = edge
            write_json(self.file, settings)
            return settings
