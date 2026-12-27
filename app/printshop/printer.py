"""Follows the printer over the home network. Nothing here changes anything on it."""

import ssl
import threading
import time

from . import maintenance, models, spool_sync
from .catalog import find_color, hex_colors
from .common import log, number, read_json, write_json
from .mqtt import PrinterConnection, Refused
from .state import find_loaded

PING_EVERY = 25  # seconds
FULL_STATUS_EVERY = 600
READ_TIMEOUT = 4
QUIET_READS = 20  # this many timeouts in a row and the printer is gone
FIRST_AMS_HT = 128  # AMS HT units are numbered from here
AMS_MODELS = {1: "AMS", 2: "AMS lite", 3: "AMS 2 Pro", 4: "AMS HT", 5: "AMS lite"}  # as Bambu Studio numbers them

PRINTING = ("RUNNING", "PAUSE", "PREPARE", "SLICING")
NOZZLES = {"hardened": "hardened steel", "stainless": "stainless steel", "tungsten": "tungsten carbide"}
# The last two characters of a code like HS01, on a printer that reports a nozzle apiece
NOZZLE_CODES = {"00": "stainless steel", "01": "hardened steel", "05": "tungsten carbide"}
BOTH_NOZZLES = 0xE  # in an AMS's `info`: not one nozzle
SWITCH_BIT = 29  # in the report's `aux`: a Filament Track Switch is fitted


def feeding(state, model=""):
    """
    The slots being printed from, as "<unit>-<tray>". With two nozzles it's what each one holds. Empty without a
    print, from the spool on the side, or if the report makes no sense.
    """
    if str(state.get("gcode_state") or "").upper() not in PRINTING:
        return set()
    if models.nozzles_of(model):
        extruders = ((state.get("device") or {}).get("extruder") or {}).get("info")
        extruders = extruders if isinstance(extruders, list) else []
        held = [int(number(item.get("snow"), -1)) for item in with_ids(extruders)]
        slots = [(value >> 8, value & 0xFF) for value in held if value >= 0]
    else:
        now = int(number((state.get("ams") or {}).get("tray_now"), -1))
        # 0-15 counts the slots of four units; an AMS HT goes by its own number. 254 and 255 are no AMS slot.
        slots = [(now // 4, now % 4)] if 0 <= now < 16 else [(now, 0)] if now >= FIRST_AMS_HT else []
    return {f"{unit}-{tray}" for unit, tray in slots if (unit < 4 or FIRST_AMS_HT <= unit < 254) and tray < 4}


def merge_report(state, report, partial=False):
    """
    Adds a report to what's known. Reports after the first only hold what changed. `partial` is for a model that
    sends nothing else after that, where a tray's `id` and `state` alone don't mean it was emptied.
    """
    for key, value in report.items():
        if key == "ams":
            if isinstance(value, dict):
                merge_ams(state.setdefault("ams", {}), value, partial)
        elif key == "device" and isinstance(value, dict):
            merge_device(state.setdefault("device", {}), value)
        elif isinstance(value, dict) and isinstance(state.get(key), dict):
            state[key].update(value)
        else:
            state[key] = value


def merge_device(known, report):
    """`device` holds a block for each part of the printer, and a report may carry only some."""
    for part, value in report.items():
        if isinstance(value, dict) and isinstance(known.get(part), dict):
            known[part].update(value)
        else:
            known[part] = value


def merge_ams(known, report, partial=False):
    """The printer sends units and trays as lists. They're kept by id, as {"ams": {unit: {"tray": {tray: …}}}}."""
    known.update({key: value for key, value in report.items() if key != "ams"})
    units = known.setdefault("ams", {})
    bits = slot_bits(known) if partial else None
    for unit in with_ids(report.get("ams")):
        known_unit = units.setdefault(str(unit["id"]), {"tray": {}})
        known_unit.update({key: value for key, value in unit.items() if key != "tray"})
        trays = known_unit["tray"]
        for tray in with_ids(unit.get("tray")):
            bare = set(tray) <= {"id", "state"}
            felt = bare and is_occupied(bits, str(unit["id"]), str(tray["id"]))
            if "tray_type" in tray or (bare and not felt):
                trays[str(tray["id"])] = tray  # a full tray, or an emptied one
            else:
                trays.setdefault(str(tray["id"]), {}).update(tray)
    if bits is not None:  # a slot the AMS says is empty, though nothing was said about its tray
        for unit_id, unit in units.items():
            for tray_id in unit["tray"]:
                if is_occupied(bits, unit_id, tray_id) is False:
                    unit["tray"][tray_id] = {"id": tray_id}


def slot_bits(ams):
    """The AMS's bit field saying which slots hold a spool, or None."""
    try:
        return int(str(ams.get("tray_exist_bits")), 16)
    except ValueError:
        return None


def with_ids(items):
    return [item for item in items or [] if isinstance(item, dict) and "id" in item]


def parse_tray(tray, occupied=None):
    """`occupied` says whether the AMS feels a spool in the slot, or None if it doesn't say."""
    kind = str(tray.get("tray_type") or "").strip()
    if occupied is False or not kind:
        # A spool without a tag that nobody has set on the printer yet
        return {"loaded": False, "present": bool(occupied) and len(tray) > 1}
    tag = spool_sync.clean_tag(tray.get("tray_uuid"))
    hexes = hex_colors(tray.get("cols") or [tray.get("tray_color")])
    line = str(tray.get("tray_sub_brands") or "").strip() or kind
    known = find_color(tray.get("tray_info_idx"), str(tray.get("tray_id_name") or ""), line, hexes)
    total = number(tray.get("tray_weight")) or None
    return {
        "loaded": True,
        "rfid": tag,
        "type": kind,
        "line": known["line"] if known and tag else line,
        "color": known["name"] if known and tag else "",
        "hex": hexes,
        "clear": str(tray.get("tray_color") or "")[6:8].upper() not in ("", "FF"),
        "total": total,
        "left": grams_left(tray, total) if tag else None,
    }


def grams_left(tray, total):
    grams, percent = number(tray.get("remain_g"), -1), number(tray.get("remain"), -1)
    if grams >= 0:
        return grams
    if 0 <= percent <= 100 and total:
        return round(total * percent / 100)
    return None


def model_of(unit_id, unit):
    """Which AMS it is, from the last hex digit of its `info`, or "" if it doesn't say."""
    try:
        kind = int(str(unit.get("info")), 16) & 0xF
    except ValueError:
        kind = 0
    is_ht = number(unit_id, 0) >= FIRST_AMS_HT
    return AMS_MODELS.get(kind, "AMS HT" if is_ht else "")


def unit_model(unit_id, unit, printer_model="", picked=""):
    """As `model_of`, but a lite that doesn't say what it is goes by what was picked in setup."""
    kind = model_of(unit_id, unit)
    takes = models.MODELS[printer_model].ams if printer_model in models.MODELS else ()
    return kind or (picked if picked == models.AMS_LITE and picked in takes else "")


def is_occupied(bits, unit, tray):
    """Reads one slot from the AMS's bit field: four bits to a unit, then one for each AMS HT."""
    if bits is None or not unit.isdigit() or not tray.isdigit():
        return None
    unit, tray = int(unit), int(tray)
    if unit < 4:
        bit = unit * 4 + tray
    elif unit >= FIRST_AMS_HT:
        bit = 16 + unit - FIRST_AMS_HT + tray
    else:
        return None
    return bool(bits >> bit & 1)


def explain(error, ip):
    """What to tell the owner about a failed connection."""
    if isinstance(error, ConnectionRefusedError):
        return f"Something answered at {ip}, but not a printer. Check the IP address on the printer's screen."
    if isinstance(error, OSError) and not isinstance(error, (ConnectionError, ssl.SSLError)):
        return f"No answer from the printer at {ip}. It may be off, or its IP address may have changed."
    return str(error) or type(error).__name__


class Printer(threading.Thread):
    """Keeps a connection open and passes on what the printer says."""

    def __init__(self, folder, library, accessories, projects, care, settings):
        super().__init__(daemon=True)
        self.settings_file = folder / "printer.json"
        self.library, self.accessories = library, accessories
        self.projects, self.care, self.settings = projects, care, settings
        self.lock = threading.Lock()  # for `state`
        self.state = {}
        self.serial = self.model = self.ams = ""  # `ams` is the one picked in setup
        self.asked_at, self.state_of = 0, ""  # when a full status was last asked for, and whose state is kept
        self.status, self.error, self.last_report = "off", "", 0

    # ── staying connected ──

    def run(self):
        while True:
            try:
                settings = read_json(self.settings_file)
            except ValueError:
                settings = None
            if not settings or not settings.get("ip"):  # none yet, or only the model was picked
                self.status = "off"
                time.sleep(3)
                continue
            changed = self.changed_at()
            self.wait_for_change(changed, self.follow(settings))

    def changed_at(self):
        """When setup last wrote the settings, or None if they're gone."""
        try:
            return self.settings_file.stat().st_mtime
        except FileNotFoundError:
            return None

    def wait_for_change(self, changed, seconds):
        end = time.time() + seconds
        while time.time() < end and self.changed_at() == changed:
            time.sleep(1)

    def follow(self, settings):
        """Listens until the connection ends. Returns how many seconds to wait before trying again."""
        if self.status != "online":
            self.status = "connecting"
        try:
            self.listen(settings)
            return 0
        except Refused as error:
            self.status, self.error = "error", str(error)
            return 300
        except (OSError, ValueError) as error:
            self.status, self.error = "offline", explain(error, settings["ip"])
            return 15
        except Exception as error:  # a firmware change must not stop the page
            log("printer:", repr(error))
            self.status = "error"
            self.error = f"Couldn't understand the printer's report ({type(error).__name__})"
            return 60

    def seed(self, model, serial, status):
        """Takes over a full status that setup just got, so a model that limits how often isn't asked again."""
        with self.lock:
            self.state = {}
            merge_report(self.state, status, models.MODELS[model].partial)
            self.state_of, self.asked_at = serial, time.time()

    def listen(self, settings):
        self.serial = str(settings["serial"])
        self.model = settings.get("model") or models.model_of_serial(self.serial) or models.FIRST
        self.ams = settings.get("ams") or ""
        changed = self.changed_at()
        connection = PrinterConnection(settings["ip"], settings["serial"], settings["code"], settings.get("pin"))
        try:
            if not settings.get("pin"):
                write_json(self.settings_file, settings | {"pin": connection.fingerprint}, 0o600)
                changed = self.changed_at()
            connection.socket.settimeout(READ_TIMEOUT)
            model = models.MODELS.get(self.model, models.MODELS[models.FIRST])
            with self.lock:
                if self.state_of != self.serial:
                    self.state, self.state_of, self.asked_at = {}, self.serial, 0
                elif not model.report_every:
                    self.state = {}  # it's all about to be sent again
            quiet, pinged, missed = 0, time.time(), True
            while self.changed_at() == changed:
                # Ask for everything on connecting and now and then, but never sooner than the model can take
                since = time.time() - self.asked_at
                if (missed and since >= model.report_every) or since > FULL_STATUS_EVERY:
                    connection.request_status()
                    self.asked_at, missed = time.time(), False
                report = None
                try:
                    report = connection.next_report()
                    quiet = 0
                except TimeoutError:
                    quiet += 1
                    if quiet > QUIET_READS:
                        raise ConnectionError("The printer stopped responding") from None
                if time.time() - pinged > PING_EVERY:
                    connection.ping()
                    pinged = time.time()
                if report and isinstance(report.get("print"), dict):
                    self.receive(report["print"])
        finally:
            connection.close()

    def receive(self, report):
        with self.lock:
            merge_report(self.state, report, models.MODELS.get(self.model, models.MODELS[models.FIRST]).partial)
            self.last_report = time.time()
        self.care.record_counters(report.get("care"))
        self.status, self.error = "online", ""
        if not {"ams", "gcode_state", "subtask_name"} & set(report):
            return
        trays = self.trays()
        if "ams" in report:
            spool_sync.from_printer(self.library, trays)
            self.accessories.connected(self.models())
        with self.lock:
            job = {k: self.state.get(k) for k in ("gcode_state", "subtask_name", "subtask_id", "task_id")}
            job["model"] = self.model
            fed = self.rolls(trays, feeding(self.state, self.model))
        emptied = {slot for slot, tray in trays.items() if not tray.get("loaded")}
        ran_out = self.projects.prints.track(job, self.weights(trays), fed, emptied)
        if ran_out:
            spool_sync.ran_out(self.library, ran_out)

    def rolls(self, trays, slots):
        """{spool id: its slot, material and color} for the spools in `slots`."""
        rolls = {}
        edge = self.settings.view()["edge_g"] if slots else 0
        with self.library.lock:
            for slot in slots & trays.keys():
                tray = trays[slot]
                if not tray.get("loaded"):
                    continue
                spool = self.library.find(find_loaded(tray | {"id": slot}, tray["rfid"], self.library.data))
                if spool:
                    about = {key: spool[key] for key in ("line", "color", "hex")}
                    rolls[spool["id"]] = {"slot": slot, "edge": 0 < edge >= spool["left"]} | about
        return rolls

    def models(self):
        """Which AMS units are connected."""
        with self.lock:
            units = (self.state.get("ams") or {}).get("ams") or {}
            return [unit_model(unit_id, unit, self.model, self.ams) for unit_id, unit in units.items()]

    def weights(self, trays):
        """{spool id: grams left} for the tagged spools now loaded."""
        weights = {}
        with self.library.lock:
            for tray in trays.values():
                spool = self.library.find_by("rfid", tray.get("rfid"))
                if spool and tray["left"] is not None:
                    weights[spool["id"]] = tray["left"]
        return weights

    # ── what the page shows ──

    def trays(self):
        """{"<unit>-<tray>": tray}, counted from 0 like the printer does."""
        with self.lock:
            ams = self.state.get("ams") or {}
            bits = slot_bits(ams)
            return {
                f"{unit_id}-{tray_id}": parse_tray(tray, is_occupied(bits, unit_id, tray_id))
                for unit_id, unit in (ams.get("ams") or {}).items()
                for tray_id, tray in unit["tray"].items()
            }

    def view(self):
        if self.status == "off":
            return {"status": "off"}
        trays = self.trays()
        with self.lock:
            state = self.state
            units = (state.get("ams") or {}).get("ams") or {}
            in_order = sorted(units.items(), key=lambda item: number(item[0], 0))
            shown = view_units(in_order, trays, self.model, self.ams, state.get("aux"))
            in_use = feeding(state, self.model) if self.status == "online" else set()
            for unit in shown:
                for slot in unit["slots"]:
                    slot["feeding"] = slot["id"] in in_use
            return {
                "status": self.status,
                "error": self.error,
                "last": self.last_report,
                "units": shown,
                "job": view_job(state),
                "nozzles": view_nozzles(state, self.model),
                "live": maintenance.live_readings(state, self.model) if self.status == "online" else {},
            }

    def care_view(self, parts, model):
        with self.lock:
            codes = maintenance.health_codes(self.state) if self.status == "online" else []
        return self.care.view(self.projects.prints.copy(), self.serial, codes, parts, model)


def unit_names(models):
    """What each AMS is called: by what it is, numbered only to tell two of a kind apart."""
    kinds = [model or "AMS" for model in models]
    return [f"{kind} #{kinds[: i + 1].count(kind)}" if kinds.count(kind) > 1 else kind for i, kind in enumerate(kinds)]


def two_nozzles(state, names):
    block = (state.get("device") or {}).get("nozzle") or {}
    fitted = int(number(block.get("exist"), 0))
    found = {}
    for item in with_ids(block.get("info") if isinstance(block.get("info"), list) else []):
        at = int(number(item["id"], -1))
        if 0 <= at < len(names) and (not fitted or fitted >> at & 1):
            made = NOZZLE_CODES.get(str(item.get("type") or "")[2:4], "")
            found[names[at]] = nozzle(names[at], item.get("diameter"), made)
    return [found[name] for name in sorted(names, key=lambda n: n != "main") if found.get(name)]


def hex_bits(value):
    try:
        return int(str(value), 16)
    except ValueError:
        return None


def feeds(unit, aux, printer_model):
    """Which nozzle an AMS feeds: a name, "both", or "" if there's one nozzle or the printer doesn't say."""
    names = models.nozzles_of(printer_model)
    info = hex_bits(unit.get("info"))
    if not names or info is None:
        return ""
    at = info >> 8 & 0xF
    if at == BOTH_NOZZLES:
        return "both" if (hex_bits(aux) or 0) >> SWITCH_BIT & 1 else ""
    return names[at] if at < len(names) else ""


def view_units(units, trays, printer_model="", picked="", aux=None):
    kinds = [unit_model(unit_id, unit, printer_model, picked) for unit_id, unit in units]
    names = unit_names(kinds)
    return [
        view_unit(unit_id, unit, kind, name, trays) | {"feeds": feeds(unit, aux, printer_model)}
        for (unit_id, unit), kind, name in zip(units, kinds, names)
    ]


def view_unit(unit_id, unit, kind, name, trays):
    slots = []
    for tray_id in sorted(unit["tray"], key=lambda t: number(t, 0)):
        slot = f"{unit_id}-{tray_id}"
        slots.append(trays[slot] | {"id": slot, "n": int(number(tray_id, 0)) + 1})
    boxed = kind != models.AMS_LITE  # an open one has no sensors or heater
    return {
        "id": unit_id,
        "model": kind,
        "name": name,
        "humidity": (number(unit.get("humidity_raw")) or None) if boxed else None,
        "temp": (number(unit.get("temp")) or None) if boxed else None,
        "drying": int(number(unit.get("dry_time"), 0)) if boxed else 0,
        "slots": slots,
    }


def view_job(state):
    stage = str(state.get("gcode_state") or "").upper()
    if stage not in PRINTING:
        return None
    return {
        "name": str(state.get("subtask_name") or "").strip(),
        "pct": number(state.get("mc_percent"), 0),
        "mins": number(state.get("mc_remaining_time")),
        "paused": stage == "PAUSE",
        "preparing": stage in ("PREPARE", "SLICING"),
        "layer": int(number(state.get("layer_num"), 0)),
        "layers": int(number(state.get("total_layer_num"), 0)),
    }


def nozzle(which, size, made):
    """One nozzle as the page shows it, or None without a size that makes sense."""
    size = number(size)
    if not size or not 0.1 <= size <= 2:
        return None
    return {"which": which, "size": f"{size:g}", "made": made}


def view_nozzles(state, printer_model=""):
    """What's fitted. With two nozzles each is named, the main one first, and only `device` is believed."""
    names = models.nozzles_of(printer_model)
    if names:
        return two_nozzles(state, names)
    kind = str(state.get("nozzle_type") or "").lower()
    made = next((material for word, material in NOZZLES.items() if word in kind), "")
    found = nozzle("", state.get("nozzle_diameter"), made)
    return [found] if found else []
