"""
What differs between printer models. web/src/lib/models.ts holds what only the page shows, under the same ids.

A model is added by describing it here and there. Nothing should take "not this model" to mean another one.
"""

from typing import NamedTuple

# The AMS units with a box around the spools, and the open one that only the A1 takes
BOXED_AMS = ("AMS 2 Pro", "AMS", "AMS HT")
AMS_LITE = "AMS lite"

# Bambu ties the P2S axes to how much it prints: (hours a day at least, months between) for each
P2S_AXES = {"xy": ((5, 1), (1, 2), (0, 3)), "z": ((5, 3), (1, 4), (0, 5))}

# Each comes round after a number of `prints` or `days`, or by the axes above. `must` is what Bambu requires,
# and `uses` finds the spares it takes among the accessories.
P2S_TASKS = [
    {
        "id": "xy",
        "name": "Oil the X and Y rods",
        "must": True,
        "uses": "oil",
        "how": "Wipe the rods with a lint-free cloth, put on a little lubricant oil, then move the print head "
        "around by hand to spread it. Printer off and cool.",
    },
    {
        "id": "z",
        "name": "Grease the Z screws",
        "must": True,
        "uses": "grease",
        "how": "Wipe the old grease and dust off the three lead screws, put on a thin layer of lubricant grease, "
        "and oil the smooth rods beside them. Then run the bed up and down a few times.",
    },
    {
        "id": "plate",
        "name": "Wash the build plate",
        "prints": 10,
        "how": "Warm water and dish soap once it's cool, then don't touch the surface. "
        "Worth doing sooner if prints stop sticking.",
    },
    {
        "id": "tip",
        "name": "Check nozzle and sock",
        "days": 30,
        "uses": "sock|wip",
        "how": "Look for burnt plastic on the nozzle, tears in the silicone sock, and a worn or clogged wiper. "
        "Check the filament cutter while you're there.",
    },
    {
        "id": "dust",
        "name": "Clear scraps, wipe fans",
        "days": 30,
        "how": "Empty the purge chute, pick stray filament out of the chamber, and wipe the fans and vents.",
    },
    {
        "id": "tubes",
        "name": "Check AMS tubes",
        "days": 60,
        "uses": "ptfe|tube",
        "how": "Look for grooves, kinks or anything that drags. Bambu suggests new tubes about every two months "
        "in normal use, sooner with carbon fiber or other abrasive filament.",
    },
    {
        "id": "dry",
        "name": "Check AMS desiccant",
        "days": 30,
        "uses": "desiccant",
        "ams": BOXED_AMS,
        "how": "Orange beads are dry. Once most are dark purple, dry them at 80 to 90 °C (never above 100 °C) "
        "or swap them.",
    },
]


# From Bambu's P1 series maintenance page. Its X rods are carbon and must never be oiled. The last four are reminders
# for what Bambu says to do as needed, or after so many rolls, which printshop can't count.
P1S_TASKS = [
    {
        "id": "x",
        "name": "Clean the X carbon rods",
        "must": True,
        "days": 30,
        "how": "Wipe each rod with isopropyl alcohol on a microfiber cloth until it comes away clean, moving the print head to reach all of both. Never put grease or oil on them.",
    },
    {
        "id": "yz",
        "name": "Clean the Y and Z rods",
        "must": True,
        "days": 30,
        "uses": "oil|grease",
        "how": "Wipe them with isopropyl alcohol on a dust-free cloth, keeping it off the bearings, then put a thin, even coat of oil or grease back so they don't rust.",
    },
    {
        "id": "rust",
        "name": "Rust-proof the Y and Z rods",
        "must": True,
        "days": 90,
        "uses": "oil|grease",
        "how": "Give the Y and Z rods their anti-rust coat of oil or grease: thin and even, with any drips on the bearings wiped up.",
    },
    {
        "id": "z",
        "name": "Grease the Z screws",
        "must": True,
        "days": 90,
        "uses": "grease",
        "how": "Clean the three lead screws, then with the bed home put on a thin coat of lubricating grease. Move the bed down, grease again, home it, and wipe off what builds up at the nuts.",
    },
    {
        "id": "fans",
        "name": "Check the cooling fans",
        "must": True,
        "days": 7,
        "how": "Printer off. Hold the blades still and blow dust off the auxiliary and hotend fans with compressed air.",
    },
    {
        "id": "plate",
        "name": "Wash the build plate",
        "prints": 10,
        "how": "Warm water and dish soap once it's cool, then don't touch the surface. Worth doing sooner if prints stop sticking. How often is printshop's suggestion, not Bambu's.",
    },
    {
        "id": "tip",
        "name": "Check nozzle, sock and wiper",
        "days": 30,
        "uses": "sock|wip|cutter",
        "how": "Clean the nozzle if it's dirty or under-extruding, and replace a worn sock or damaged wiper. Blow out the extruder if there's dust on its yellow gear. Check the cutter's blade every 3 to 5 rolls. How often is printshop's suggestion, not Bambu's.",
    },
    {
        "id": "tubes",
        "name": "Check the PTFE tubes",
        "days": 60,
        "uses": "ptfe|tube",
        "how": "Replace them when they're clearly worn. Bambu suggests looking after about 10 rolls, or 5 of abrasive filament. How often is printshop's suggestion, not Bambu's.",
    },
    {
        "id": "dry",
        "name": "Check AMS desiccant",
        "days": 30,
        "uses": "desiccant",
        "ams": BOXED_AMS,
        "how": "Orange beads are dry. Once most are dark purple, dry them at 80 to 90 °C (never above 100 °C) or swap them. How often is printshop's suggestion, not Bambu's.",
    },
]




OURS = " How often is printshop's suggestion, not Bambu's."

# From Bambu's A1 maintenance, Y-axis and AMS lite pages. An open printer with rails, not rods. The ones that say
# they're printshop's suggestion are what Bambu does as needed or by the roll, which printshop can't count.
A1_TASKS = [
    {
        "id": "x",
        "name": "Clean and oil the X rail",
        "must": True,
        "days": 30,
        "uses": "oil",
        "how": "Pick off any stray filament with tweezers and wipe the rail with a lint-free cloth. Put on lubricant "
        "oil, then slide the print head back and forth along all of it. Never put grease on it.",
    },
    {
        "id": "y",
        "name": "Clean and oil the Y rails",
        "must": True,
        "days": 30,
        "uses": "oil",
        "how": "Printer off. Push the bed to the front, open the rail cover, wipe both rails and put on lubricant oil, "
        "then slide the bed back and forth. Use oil, not grease, and wipe off any grease that's already there.",
    },
    {
        "id": "z",
        "name": "Grease the Z screws",
        "must": True,
        "days": 90,
        "uses": "grease",
        "how": "Move the print head over to the purge wiper, put lubricant grease on the two lead screws, then raise "
        "and lower the X axis by hand until it's spread along all of them.",
    },
    {
        "id": "idlers",
        "name": "Oil the idler pulleys",
        "must": True,
        "days": 90,
        "uses": "oil",
        "how": "A drop of lubricant oil on the X and Y idlers, behind their covers. Follow Bambu's wiki, and tie the "
        "print head so it can't slide off the left end while the cover is off: the bearing balls can fall out.",
    },
    {
        "id": "heater",
        "name": "Clean the hotend's heater",
        "must": True,
        "days": 30,
        "uses": "sock",
        "how": "Take off the sock and clean the hotend, then remove it and wipe the face of the heater with alcohol "
        "on a lint-free cloth. Put the sock back.",
    },
    {
        "id": "fans",
        "name": "Check the cooling fans",
        "must": True,
        "days": 7,
        "how": "Clear any dust or stray filament from the part cooling fan's duct and the hotend fan.",
    },
    {
        "id": "plate",
        "name": "Wash the build plate",
        "prints": 10,
        "how": "Warm water and dish soap once it's cool, then don't touch the surface. Worth doing sooner if prints "
        "stop sticking." + OURS,
    },
    {
        "id": "tip",
        "name": "Check sock, wipers and cutter",
        "days": 30,
        "uses": "sock|wip|cutter",
        "how": "Replace a torn sock or a damaged nozzle wiper, and clear out the purge wiper. Bambu suggests checking "
        "the cutter's blade every 3 rolls and cleaning the extruder's gear every 5, or 2 of carbon fiber." + OURS,
    },
    {
        "id": "tubes",
        "name": "Check the PTFE tubes",
        "days": 60,
        "uses": "ptfe|tube",
        "ams": BOXED_AMS,
        "how": "Replace one that's clearly worn. Bambu suggests new ones about every 6 rolls, or 2 of abrasive "
        "filament." + OURS,
    },
    {
        "id": "litetubes",
        "name": "Replace the AMS lite's tubes",
        "must": True,
        "days": 60,
        "uses": "ptfe|tube",
        "ams": (AMS_LITE,),
        "how": "Every two months, or monthly if it prints round the clock, and sooner if one is clearly worn. Cut or "
        "buy each the same length as the one it replaces.",
    },
    {
        "id": "belts",
        "name": "Check belt tension",
        "days": 180,
        "how": "Do it when the printer says a belt is loose. Bambu's wiki shows how for the X, Y and Z belts." + OURS,
    },
    {
        "id": "dry",
        "name": "Check AMS desiccant",
        "days": 30,
        "uses": "desiccant",
        "ams": BOXED_AMS,
        "how": "Orange beads are dry. Once most are dark purple, dry them at 80 to 90 °C (never above 100 °C) or "
        "swap them." + OURS,
    },
    {
        "id": "lite",
        "name": "Clean the AMS lite",
        "days": 90,
        "ams": (AMS_LITE,),
        "how": "Clear dust from the spool holders and the filament hub on the print head, and check that the hub is "
        "firmly on and the three claws on each holder are tight." + OURS,
    },
]

# Spares that aren't the same on every printer. A new one records which it was added for.
SPECIFIC_SPARES = ("Silicone sock", "Filament cutter", "Nozzle wiping pad", "Purge wiper")


# The mini has a single screw, a rail up its one upright and a fan for its mainboard. From Bambu's A1 mini
# maintenance page.
def _a1_job(job_id):
    return next(job for job in A1_TASKS if job["id"] == job_id)


A1_MINI_TASKS = [
    _a1_job("x"),
    {
        "id": "zrail",
        "name": "Clean and oil the Z rail",
        "must": True,
        "days": 30,
        "uses": "oil",
        "how": "Clear the rail and its groove, put on lubricant oil, the filling hole in the middle of the slider too, "
        "then turn the printer on and move the Z axis up and down.",
    },
    _a1_job("y"),
    {
        "id": "z",
        "name": "Grease the lead screw",
        "must": True,
        "days": 90,
        "uses": "grease|oil",
        "how": "Put grease on the working length of the screw and on its bottom bearing, then turn the printer on and "
        "move the X axis up and down. Oil does too, but dries sooner.",
    },
    {
        "id": "idlers",
        "name": "Oil the X idler pulley",
        "must": True,
        "days": 90,
        "uses": "oil",
        "how": "A drop of lubricant oil between the belt and the pulley, by the X axis's end cover.",
    },
    _a1_job("heater"),
    _a1_job("fans")
    | {"how": "Clear any dust or stray filament from the part cooling and hotend fans. Do the mainboard's when the "
       "printer says."},
    _a1_job("plate"),
    _a1_job("tip"),
    _a1_job("tubes"),
    _a1_job("litetubes"),
    _a1_job("belts") | {"how": "Do it when the printer says a belt is loose. Bambu's wiki shows how for X and Y." + OURS},
    _a1_job("dry"),
    _a1_job("lite"),
]

A1_SPARES = ("Purge wiper", "PTFE tube", "Unclogging pin", "Nozzle wiping pad", "Scraper", "Lubricant oil",
             "Lubricant grease")
A1_MINI_SPARES = ("Purge wiper", "PTFE tube", "Unclogging pin", "Lubricant oil", "Lubricant grease", "Scraper")


def stock_parts(nozzle):
    """The plate and hotend a printer comes with, on it. `nozzle` is what the hotend is made of."""
    return (
        {"kind": "plate", "name": "Textured PEI plate"},
        {"kind": "nozzle", "name": "Hotend", "size": "0.4", "material": nozzle},
    )


P2S_SPARES = ("Silicone sock", "Filament cutter", "Nozzle wiping pad", "Lubricant oil", "Lubricant grease")

# From Bambu's packing list: it has a left and a right filament cutter
X2D_SPARES = ("Silicone sock", "Filament cutter", "Filament cutter", "Nozzle wiping pad", "Unclogging pin",
              "Flow blocker", "Scraper", "PTFE tube", "Lubricant oil", "Lubricant grease")


def x2d_stock():
    """As `stock_parts`, with three hotends: the two fitted and the spare in the box."""
    plate, hotend = stock_parts("Hardened steel")
    return (plate, hotend | {"qty": 3})


def _p2s_job(job_id, **changed):
    return next(job for job in P2S_TASKS if job["id"] == job_id) | changed


def _ours(job_id, name, days, how, **more):
    """A job Bambu gives no interval for."""
    return {"id": job_id, "name": name, "days": days, "how": how + OURS} | more


# From Bambu's X2D maintenance and lubrication pages (specs/004-x2d-support/bambu-notes.md). The axes go by the
# P2S's intervals, which are Bambu's for both.
X2D_TASKS = [
    _p2s_job("xy", how="Wipe the rods with alcohol on a lint-free cloth, put on a little lubricant oil, never grease, "
             "then slide the print head along them to spread it. Printer off. The rods at the back need none."),
    _p2s_job("z", name="Grease the Z screws, oil the Z rods",
             how="Clean the three lead screws and the two rods, put lubricant grease on the screws and oil on the rods "
             "and the bearings under the screws, run the bed up and down, then do a full calibration."),
    {"id": "camera", "name": "Clean the live view camera", "must": True, "days": 180,
     "how": "Wipe the lens. Sooner if you print ABS or other filament that gives off fumes."},
    _ours("nozzles", "Clean both nozzles", 30, "Heat them to about 250 °C, take both off wearing heat-resistant "
          "gloves, and wipe them and the heater blocks with a paper towel.", uses="sock"),
    _ours("dust", "Clean inside the chamber", 30, "Brush out scraps, wipe the bottom and walls with alcohol, and "
          "wipe the chamber fans."),
    _ours("extruder", "Clean the main extruder", 90, "Blow out debris from the top with the tube and hotend off, "
          "then put a little grease on the gears.", uses="grease"),
    _ours("auxiliary", "Clean the auxiliary extruder", 90, "Printer off. Take it off the back panel, blow out its "
          "gears and filament path, and grease the black gear if it needs it.", uses="grease"),
    {"id": "plate", "name": "Wash the build plate", "prints": 10,
     "how": "Warm water and dish soap once it's cool, then don't touch the surface. Worth doing sooner if prints "
     "stop sticking." + OURS},
    _ours("tip", "Check wiper, socks and cutters", 30, "Replace a damaged silicone wiper or torn sock. Bambu "
          "suggests checking the cutters' blades every 8 to 12 rolls, or 6 to 10 of abrasive filament.",
          uses="sock|wip|cutter"),
    _ours("filter", "Check the carbon filter", 90, "Replace it when it's heavily soiled, and rinse and dry its cover.",
          uses="filter"),
    _ours("tubes", "Check the auxiliary and AMS tubes", 60, "A tube that still moves in its locking nut has a worn "
          "end. Replace any that's grooved, kinked or worn.", uses="ptfe|tube"),
    _ours("dry", "Check AMS desiccant", 30, "Orange beads are dry. Once most are dark purple, dry them at 80 to "
          "90 °C (never above 100 °C) or swap them.", uses="desiccant", ams=BOXED_AMS),
]


class Model(NamedTuple):
    serial: str  # what its serial numbers start with
    offered: bool  # whether setup lets it be picked yet
    readings: tuple  # which of the printer's live readings mean something
    report_every: int  # seconds to leave between requests for a full status, or 0 for no limit
    partial: bool  # after the full status, it only reports what changed
    tasks: list  # the upkeep jobs
    axes: dict  # how often, for the jobs that go by hours of printing a day
    stock: tuple  # the plate and hotend it comes with
    spares: tuple  # the other things in the box that are worth keeping track of
    ams: tuple  # the AMS units it takes, in the order setup offers them
    hotends: str  # the hotends it takes go by this, which printers that share them have in common
    bed: int  # millimeters across, which its build plates have to match
    family: str  # how an order's lines are matched to it
    lite_spares: tuple = ()  # also in the box when it comes with an AMS lite
    nozzles: tuple = ()  # on a printer with two, their names by the id it reports them under


MODELS = {
    "P2S": Model("22E", True, ("nozzle", "bed", "chamber", "wifi"), 0, False, P2S_TASKS, P2S_AXES, stock_parts("Hardened steel"), P2S_SPARES, BOXED_AMS, "P2S", 256, "P2"),
    "P1S": Model("01P", True, ("nozzle", "bed", "wifi"), 300, True, P1S_TASKS, {}, stock_parts("Stainless steel"), ("Unclogging pin",), BOXED_AMS, "P1S", 256, "P1"),
    "A1": Model("039", True, ("nozzle", "bed", "wifi"), 300, True, A1_TASKS, {}, stock_parts("Stainless steel"), A1_SPARES, (AMS_LITE, *BOXED_AMS), "A1", 256, "A1", ("Filament cutter",)),
    "A1 mini": Model("030", True, ("nozzle", "bed", "wifi"), 300, True, A1_MINI_TASKS, {}, stock_parts("Stainless steel"), A1_MINI_SPARES, (AMS_LITE, *BOXED_AMS), "A1", 180, "AM"),
    "X2D": Model("20P", True, ("nozzle", "bed", "chamber", "wifi"), 0, False, X2D_TASKS, P2S_AXES, x2d_stock(), X2D_SPARES, BOXED_AMS, "P2S", 256, "X2", nozzles=("auxiliary", "main")),
}

# Other printers' serial numbers start like this. From community lists, not from Bambu.
UNSUPPORTED = ("00M", "01S", "094")

# What was saved before there was more than one model is about this one
FIRST = "P2S"


def model_of_serial(serial):
    """Which model a serial number is: its id, None for a printer that isn't supported, or "" if it can't be told."""
    start = str(serial or "").strip().upper()[:3]
    if start in UNSUPPORTED:
        return None
    return next((name for name, model in MODELS.items() if model.serial == start), "")


def nozzles_of(model):
    """The names of a printer's two nozzles, by id. Empty for one with one."""
    return MODELS[model].nozzles if model in MODELS else ()


def bed_of(model):
    """Millimeters across. The first printer's if there's none."""
    return MODELS.get(model, MODELS[FIRST]).bed


def is_offered(name):
    return name in MODELS and MODELS[name].offered
