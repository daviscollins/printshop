"""Adds an order that was read by orders.py, and checked on the page, to the library."""

import re

from . import accessories as parts
from . import models
from .catalog import BY_SKU, hex_colors
from .common import is_date, number, text, today
from .library import new_spool

MOST_SPOOLS = 300


class OrderImport:
    def __init__(self, library, accessories):
        self.library, self.accessories = library, accessories

    def annotate(self, order):
        """Tells the page how much of each item is already here, and whether the order was added before."""
        model = self.accessories.model()
        for item in order["items"]:
            if item.get("part"):
                fit_to(item, model)
                owned = self.accessories.owned(item["part"], item["line"], item["color"], item["size"], item.get("fits", ""))
            else:
                owned = self.library.owned(item["line"], item["color"], item["hex"])
            item.update(owned)
        with self.library.lock:
            order["before"] = self.library.data.get("orders", {}).get(order["order"] or "-")
        return order

    def add(self, body):
        on_the_way = body.get("state") == "ordered"
        given = [re.sub(r"[^\w-]", "", str(n))[:40] for n in (body.get("orders") or [])[:20]]
        numbers = [n for n in given if n]
        note = order_note(numbers, str(body.get("date") or ""))

        spools, accessories = [], []
        for item in (body.get("items") or [])[:200]:
            line, color = text(item.get("line"), 60), text(item.get("color"), 60)
            quantity = number(item.get("qty"), 0)
            if not line or not 1 <= quantity <= 99:
                continue
            if item.get("part"):
                accessories.append(self.new_accessory(item, line, color, int(quantity), on_the_way, note))
            else:
                spools += self.new_spools(item, line, color, int(quantity), on_the_way, note)
        if not spools and not accessories:
            raise ValueError("Nothing was selected to add")
        if len(spools) > MOST_SPOOLS:
            raise ValueError(f"That's more than {MOST_SPOOLS} spools, so check the quantities")

        added = {"spools": len(spools), "parts": sum(p["qty"] for p in accessories)}
        with self.library.lock:
            self.library.spools.extend(spools)
            wishes = 0
            for part in accessories:
                wishes += self.accessories.grant_wishes(part)
                self.accessories.stock(part)
            orders = self.library.data.setdefault("orders", {})
            for order_number in numbers:
                before = orders.get(order_number) or {}
                orders[order_number] = {"added": today()} | {
                    kind: before.get(kind, 0) + count for kind, count in added.items()
                }
            self.library.save()
        return {"added": added["spools"], "parts": added["parts"], "wishes": wishes}

    def new_accessory(self, item, name, detail, quantity, on_the_way, note):
        fits = item.get("fits") if item.get("fits") in models.MODELS else self.accessories.model()
        part = parts.fill_in(
            parts.new_part(
                kind=item["part"] if item["part"] in parts.KINDS else "other",
                name=name,
                detail=detail,
                size=str(item.get("size") or "")[:4],
                qty=quantity,
                state="ordered" if on_the_way else "here",
                note=note,
            )
        )
        if parts.differs_by_printer(part) and fits:
            part["fits"] = fits
        return part

    def new_spools(self, item, line, color, quantity, on_the_way, note):
        known = BY_SKU.get(item.get("sku"))
        total = number(item.get("total"), 1000)
        refill = bool(item.get("refill"))
        return [
            new_spool(
                brand="Bambu Lab",
                line=line,
                color=color,
                type=self.type_of(line),
                total=total,
                left=total,
                state="ordered" if on_the_way else "sealed",
                hex=known["hex"] if known else hex_colors((item.get("hex") or [])[:8]),
                clear=known["clear"] if known else False,
                note=" ".join(filter(None, ("Refill." if refill else "", note))),
                refill=refill,
            )
            for _ in range(quantity)
        ]

    def type_of(self, line):
        """PETG for "PETG Basic": what other spools of the same line say, or else its first word."""
        with self.library.lock:
            types = [s["type"] for s in self.library.spools if s["type"] and s["line"].lower() == line.lower()]
        return types[-1] if types else line.split(" ")[0]


def fit_to(item, model):
    """Says so if an accessory is listed only for other printers than the chosen one, and which printer it fits."""
    listed = item.get("printers") or []
    other = bool(model and listed) and model[:2] not in listed
    if other:
        item["note"] = f"This one is listed for other printers, not the {model}. {item.get('note', '')}".strip()
    if parts.differs_by_printer({"kind": item["part"], "name": item.get("line", "")}) and model:
        meant = [m for m in models.MODELS if m[:2] in listed]
        item["fits"] = meant[0] if other and len(meant) == 1 else model


def order_note(numbers, day):
    if not numbers:
        return ""
    return f"Order {', '.join(numbers)}{', ' + day if is_date(day) else ''}."
