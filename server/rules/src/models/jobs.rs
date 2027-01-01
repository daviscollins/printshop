//! The upkeep jobs of each model, from Bambu's maintenance pages (specs/004-x2d-support/bambu-notes.md and
//! specs/008-h3c-p3c-support/printer-notes.md). Where Bambu gives no interval, it's printshop's suggestion and says so.

use super::{Ams, BOXED, Every, Job};

pub static P2S: &[Job] = &[P2S_XY, P2S_Z, P2S_PLATE, P2S_TIP, P2S_DUST, P2S_TUBES, P2S_DRY];
pub static P1S: &[Job] = &[P1S_X, P1S_YZ, P1S_RUST, P1S_Z, P1S_FANS, ANY_PLATE, P1S_TIP, P1S_TUBES, ANY_DRY];
pub static A1: &[Job] = &[
    A1_X,
    A1_Y,
    A1_Z,
    A1_IDLERS,
    A1_HEATER,
    A1_FANS,
    ANY_PLATE,
    A1_TIP,
    A1_TUBES,
    A1_LITETUBES,
    A1_BELTS,
    ANY_DRY,
    A1_LITE,
];
pub static A1_MINI: &[Job] = &[
    A1_X,
    A1_MINI_ZRAIL,
    A1_Y,
    A1_MINI_Z,
    A1_MINI_IDLERS,
    A1_HEATER,
    A1_MINI_FANS,
    ANY_PLATE,
    A1_TIP,
    A1_TUBES,
    A1_LITETUBES,
    A1_MINI_BELTS,
    ANY_DRY,
    A1_LITE,
];
pub static X2D: &[Job] = &[
    X2D_XY,
    X2D_Z,
    X2D_CAMERA,
    X2D_NOZZLES,
    X2D_DUST,
    X2D_EXTRUDER,
    X2D_AUXILIARY,
    ANY_PLATE,
    X2D_TIP,
    X2D_FILTER,
    X2D_TUBES,
    ANY_DRY,
];
pub static H3C: &[Job] = &[
    H3C_AXES,
    H3C_Z,
    H3C_BELTS,
    H3C_FILTER,
    H3C_RACK,
    H3C_LOCK,
    H3C_TOOLS,
    H3C_WHEEL,
    H3C_CAMERAS,
    H3C_DUST,
    ANY_PLATE,
    H3C_TUBES,
    H3C_DRY,
    H3C_INLETS,
    H3C_DRYER,
];
pub static P3C: &[Job] = &[
    H3C_AXES,
    H3C_Z,
    P3C_BELTS,
    H3C_FILTER,
    H3C_RACK,
    H3C_LOCK,
    H3C_TOOLS,
    H3C_WHEEL,
    P3C_CAMERAS,
    P3C_DUST,
    ANY_PLATE,
    H3C_TUBES,
    P3C_DRY,
    P3C_DRYER,
];

// The printer's own warnings that make a job due at once
const GREASE_Z: &str = "0501-0400-0003-0002";
const OIL_AXES: &str = "0501-0400-0003-0004";
const OIL_RACK: &str = "0501-0400-0003-0005";
const FILTER_LOW: &str = "2900-0000-0003-0001";
const LOOSE_BELT: &[&str] = &[
    "0300-1000-0002-0001",
    "0300-1100-0002-0001",
    "0300-2000-0001-0003",
    "0300-2000-0001-0004",
    "1A00-E400-0001-0062",
];

// Bambu ties these axes to how much it prints: from so many hours a day, so many months between
const XY_OFTEN: &[(f64, f64)] = &[(5.0, 1.0), (1.0, 2.0), (0.0, 3.0)];
const Z_OFTEN: &[(f64, f64)] = &[(5.0, 3.0), (1.0, 4.0), (0.0, 5.0)];

const USUAL: Job =
    Job { id: "", name: "", must: false, every: Every::Warning, codes: &[], uses: "", ams: &[], needs: "", how: "" };

const P2S_XY: Job = Job {
    id: "xy",
    name: "Oil the X and Y rods",
    must: true,
    every: Every::Axis(XY_OFTEN),
    uses: "oil",
    how: "Wipe the rods with a lint-free cloth, put on a little lubricant oil, then move the print head around by hand \
        to spread it. Printer off and cool.",
    ..USUAL
};

const P2S_Z: Job = Job {
    id: "z",
    name: "Grease the Z screws",
    must: true,
    every: Every::Axis(Z_OFTEN),
    codes: &[GREASE_Z],
    uses: "grease",
    how: "Wipe the old grease and dust off the three lead screws, put on a thin layer of lubricant grease, and oil the \
        smooth rods beside them. Then run the bed up and down a few times.",
    ..USUAL
};

const P2S_PLATE: Job = Job {
    id: "plate",
    name: "Wash the build plate",
    every: Every::Prints(10),
    how: "Warm water and dish soap once it's cool, then don't touch the surface. Worth doing sooner if prints stop \
        sticking.",
    ..USUAL
};

const P2S_TIP: Job = Job {
    id: "tip",
    name: "Check nozzle and sock",
    every: Every::Days(30),
    uses: "sock|wip",
    how: "Look for burnt plastic on the nozzle, tears in the silicone sock, and a worn or clogged wiper. Check the \
        filament cutter while you're there.",
    ..USUAL
};

const P2S_DUST: Job = Job {
    id: "dust",
    name: "Clear scraps, wipe fans",
    every: Every::Days(30),
    how: "Empty the purge chute, pick stray filament out of the chamber, and wipe the fans and vents.",
    ..USUAL
};

const P2S_TUBES: Job = Job {
    id: "tubes",
    name: "Check AMS tubes",
    every: Every::Days(60),
    uses: "ptfe|tube",
    how: "Look for grooves, kinks or anything that drags. Bambu suggests new tubes about every two months in normal \
        use, sooner with carbon fiber or other abrasive filament.",
    ..USUAL
};

const P2S_DRY: Job = Job {
    id: "dry",
    name: "Check AMS desiccant",
    every: Every::Days(30),
    uses: "desiccant",
    ams: BOXED,
    how: "Orange beads are dry. Once most are dark purple, dry them at 80 to 90 °C (never above 100 °C) or swap them.",
    ..USUAL
};

const P1S_X: Job = Job {
    id: "x",
    name: "Clean the X carbon rods",
    must: true,
    every: Every::Days(30),
    how: "Wipe each rod with isopropyl alcohol on a microfiber cloth until it comes away clean, moving the print head \
        to reach all of both. Never put grease or oil on them.",
    ..USUAL
};

const P1S_YZ: Job = Job {
    id: "yz",
    name: "Clean the Y and Z rods",
    must: true,
    every: Every::Days(30),
    uses: "oil|grease",
    how: "Wipe them with isopropyl alcohol on a dust-free cloth, keeping it off the bearings, then put a thin, even \
        coat of oil or grease back so they don't rust.",
    ..USUAL
};

const P1S_RUST: Job = Job {
    id: "rust",
    name: "Rust-proof the Y and Z rods",
    must: true,
    every: Every::Days(90),
    uses: "oil|grease",
    how: "Give the Y and Z rods their anti-rust coat of oil or grease: thin and even, with any drips on the bearings \
        wiped up.",
    ..USUAL
};

const P1S_Z: Job = Job {
    id: "z",
    name: "Grease the Z screws",
    must: true,
    every: Every::Days(90),
    codes: &[GREASE_Z],
    uses: "grease",
    how: "Clean the three lead screws, then with the bed home put on a thin coat of lubricating grease. Move the bed \
        down, grease again, home it, and wipe off what builds up at the nuts.",
    ..USUAL
};

const P1S_FANS: Job = Job {
    id: "fans",
    name: "Check the cooling fans",
    must: true,
    every: Every::Days(7),
    how: "Printer off. Hold the blades still and blow dust off the auxiliary and hotend fans with compressed air.",
    ..USUAL
};

const ANY_PLATE: Job = Job {
    id: "plate",
    name: "Wash the build plate",
    every: Every::Prints(10),
    how: "Warm water and dish soap once it's cool, then don't touch the surface. Worth doing sooner if prints stop \
        sticking. How often is printshop's suggestion, not Bambu's.",
    ..USUAL
};

const P1S_TIP: Job = Job {
    id: "tip",
    name: "Check nozzle, sock and wiper",
    every: Every::Days(30),
    uses: "sock|wip|cutter",
    how: "Clean the nozzle if it's dirty or under-extruding, and replace a worn sock or damaged wiper. Blow out the \
        extruder if there's dust on its yellow gear. Check the cutter's blade every 3 to 5 rolls. How often is \
        printshop's suggestion, not Bambu's.",
    ..USUAL
};

const P1S_TUBES: Job = Job {
    id: "tubes",
    name: "Check the PTFE tubes",
    every: Every::Days(60),
    uses: "ptfe|tube",
    how: "Replace them when they're clearly worn. Bambu suggests looking after about 10 rolls, or 5 of abrasive \
        filament. How often is printshop's suggestion, not Bambu's.",
    ..USUAL
};

const ANY_DRY: Job = Job {
    id: "dry",
    name: "Check AMS desiccant",
    every: Every::Days(30),
    uses: "desiccant",
    ams: BOXED,
    how: "Orange beads are dry. Once most are dark purple, dry them at 80 to 90 °C (never above 100 °C) or swap them. \
        How often is printshop's suggestion, not Bambu's.",
    ..USUAL
};

const A1_X: Job = Job {
    id: "x",
    name: "Clean and oil the X rail",
    must: true,
    every: Every::Days(30),
    uses: "oil",
    how: "Pick off any stray filament with tweezers and wipe the rail with a lint-free cloth. Put on lubricant oil, \
        then slide the print head back and forth along all of it. Never put grease on it.",
    ..USUAL
};

const A1_Y: Job = Job {
    id: "y",
    name: "Clean and oil the Y rails",
    must: true,
    every: Every::Days(30),
    uses: "oil",
    how: "Printer off. Push the bed to the front, open the rail cover, wipe both rails and put on lubricant oil, then \
        slide the bed back and forth. Use oil, not grease, and wipe off any grease that's already there.",
    ..USUAL
};

const A1_Z: Job = Job {
    id: "z",
    name: "Grease the Z screws",
    must: true,
    every: Every::Days(90),
    codes: &[GREASE_Z],
    uses: "grease",
    how: "Move the print head over to the purge wiper, put lubricant grease on the two lead screws, then raise and \
        lower the X axis by hand until it's spread along all of them.",
    ..USUAL
};

const A1_IDLERS: Job = Job {
    id: "idlers",
    name: "Oil the idler pulleys",
    must: true,
    every: Every::Days(90),
    uses: "oil",
    how: "A drop of lubricant oil on the X and Y idlers, behind their covers. Follow Bambu's wiki, and tie the print \
        head so it can't slide off the left end while the cover is off: the bearing balls can fall out.",
    ..USUAL
};

const A1_HEATER: Job = Job {
    id: "heater",
    name: "Clean the hotend's heater",
    must: true,
    every: Every::Days(30),
    uses: "sock",
    how: "Take off the sock and clean the hotend, then remove it and wipe the face of the heater with alcohol on a \
        lint-free cloth. Put the sock back.",
    ..USUAL
};

const A1_FANS: Job = Job {
    id: "fans",
    name: "Check the cooling fans",
    must: true,
    every: Every::Days(7),
    how: "Clear any dust or stray filament from the part cooling fan's duct and the hotend fan.",
    ..USUAL
};

const A1_TIP: Job = Job {
    id: "tip",
    name: "Check sock, wipers and cutter",
    every: Every::Days(30),
    uses: "sock|wip|cutter",
    how: "Replace a torn sock or a damaged nozzle wiper, and clear out the purge wiper. Bambu suggests checking the \
        cutter's blade every 3 rolls and cleaning the extruder's gear every 5, or 2 of carbon fiber. How often is \
        printshop's suggestion, not Bambu's.",
    ..USUAL
};

const A1_TUBES: Job = Job {
    id: "tubes",
    name: "Check the PTFE tubes",
    every: Every::Days(60),
    uses: "ptfe|tube",
    ams: BOXED,
    how: "Replace one that's clearly worn. Bambu suggests new ones about every 6 rolls, or 2 of abrasive filament. How \
        often is printshop's suggestion, not Bambu's.",
    ..USUAL
};

const A1_LITETUBES: Job = Job {
    id: "litetubes",
    name: "Replace the AMS lite's tubes",
    must: true,
    every: Every::Days(60),
    uses: "ptfe|tube",
    ams: &[Ams::Lite],
    how: "Every two months, or monthly if it prints round the clock, and sooner if one is clearly worn. Cut or buy \
        each the same length as the one it replaces.",
    ..USUAL
};

const A1_BELTS: Job = Job {
    id: "belts",
    name: "Check belt tension",
    every: Every::Days(180),
    how: "Do it when the printer says a belt is loose. Bambu's wiki shows how for the X, Y and Z belts. How often is \
        printshop's suggestion, not Bambu's.",
    ..USUAL
};

const A1_LITE: Job = Job {
    id: "lite",
    name: "Clean the AMS lite",
    every: Every::Days(90),
    ams: &[Ams::Lite],
    how: "Clear dust from the spool holders and the filament hub on the print head, and check that the hub is firmly \
        on and the three claws on each holder are tight. How often is printshop's suggestion, not Bambu's.",
    ..USUAL
};

const A1_MINI_ZRAIL: Job = Job {
    id: "zrail",
    name: "Clean and oil the Z rail",
    must: true,
    every: Every::Days(30),
    uses: "oil",
    how: "Clear the rail and its groove, put on lubricant oil, the filling hole in the middle of the slider too, then \
        turn the printer on and move the Z axis up and down.",
    ..USUAL
};

const A1_MINI_Z: Job = Job {
    id: "z",
    name: "Grease the lead screw",
    must: true,
    every: Every::Days(90),
    codes: &[GREASE_Z],
    uses: "grease|oil",
    how: "Put grease on the working length of the screw and on its bottom bearing, then turn the printer on and move \
        the X axis up and down. Oil does too, but dries sooner.",
    ..USUAL
};

const A1_MINI_IDLERS: Job = Job {
    id: "idlers",
    name: "Oil the X idler pulley",
    must: true,
    every: Every::Days(90),
    uses: "oil",
    how: "A drop of lubricant oil between the belt and the pulley, by the X axis's end cover.",
    ..USUAL
};

const A1_MINI_FANS: Job = Job {
    id: "fans",
    name: "Check the cooling fans",
    must: true,
    every: Every::Days(7),
    how: "Clear any dust or stray filament from the part cooling and hotend fans. Do the mainboard's when the printer \
        says.",
    ..USUAL
};

const A1_MINI_BELTS: Job = Job {
    id: "belts",
    name: "Check belt tension",
    every: Every::Days(180),
    how: "Do it when the printer says a belt is loose. Bambu's wiki shows how for X and Y. How often is printshop's \
        suggestion, not Bambu's.",
    ..USUAL
};

const X2D_XY: Job = Job {
    id: "xy",
    name: "Oil the X and Y rods",
    must: true,
    every: Every::Axis(XY_OFTEN),
    uses: "oil",
    how: "Wipe the rods with alcohol on a lint-free cloth, put on a little lubricant oil, never grease, then slide the \
        print head along them to spread it. Printer off. The rods at the back need none.",
    ..USUAL
};

const X2D_Z: Job = Job {
    id: "z",
    name: "Grease the Z screws, oil the Z rods",
    must: true,
    every: Every::Axis(Z_OFTEN),
    codes: &[GREASE_Z],
    uses: "grease",
    how: "Clean the three lead screws and the two rods, put lubricant grease on the screws and oil on the rods and the \
        bearings under the screws, run the bed up and down, then do a full calibration.",
    ..USUAL
};

const X2D_CAMERA: Job = Job {
    id: "camera",
    name: "Clean the live view camera",
    must: true,
    every: Every::Days(180),
    how: "Wipe the lens. Sooner if you print ABS or other filament that gives off fumes.",
    ..USUAL
};

const X2D_NOZZLES: Job = Job {
    id: "nozzles",
    name: "Clean both nozzles",
    every: Every::Days(30),
    uses: "sock",
    how: "Heat them to about 250 °C, take both off wearing heat-resistant gloves, and wipe them and the heater blocks \
        with a paper towel. How often is printshop's suggestion, not Bambu's.",
    ..USUAL
};

const X2D_DUST: Job = Job {
    id: "dust",
    name: "Clean inside the chamber",
    every: Every::Days(30),
    how: "Brush out scraps, wipe the bottom and walls with alcohol, and wipe the chamber fans. How often is \
        printshop's suggestion, not Bambu's.",
    ..USUAL
};

const X2D_EXTRUDER: Job = Job {
    id: "extruder",
    name: "Clean the main extruder",
    every: Every::Days(90),
    uses: "grease",
    how: "Blow out debris from the top with the tube and hotend off, then put a little grease on the gears. How often \
        is printshop's suggestion, not Bambu's.",
    ..USUAL
};

const X2D_AUXILIARY: Job = Job {
    id: "auxiliary",
    name: "Clean the auxiliary extruder",
    every: Every::Days(90),
    uses: "grease",
    how: "Printer off. Take it off the back panel, blow out its gears and filament path, and grease the black gear if \
        it needs it. How often is printshop's suggestion, not Bambu's.",
    ..USUAL
};

const X2D_TIP: Job = Job {
    id: "tip",
    name: "Check wiper, socks and cutters",
    every: Every::Days(30),
    uses: "sock|wip|cutter",
    how: "Replace a damaged silicone wiper or torn sock. Bambu suggests checking the cutters' blades every 8 to 12 \
        rolls, or 6 to 10 of abrasive filament. How often is printshop's suggestion, not Bambu's.",
    ..USUAL
};

const X2D_FILTER: Job = Job {
    id: "filter",
    name: "Check the carbon filter",
    every: Every::Days(90),
    uses: "filter",
    how: "Replace it when it's heavily soiled, and rinse and dry its cover. How often is printshop's suggestion, not \
        Bambu's.",
    ..USUAL
};

const X2D_TUBES: Job = Job {
    id: "tubes",
    name: "Check the auxiliary and AMS tubes",
    every: Every::Days(60),
    uses: "ptfe|tube",
    how: "A tube that still moves in its locking nut has a worn end. Replace any that's grooved, kinked or worn. How \
        often is printshop's suggestion, not Bambu's.",
    ..USUAL
};

const H3C_AXES: Job = Job {
    id: "axes",
    name: "Oil the X, Y and Z axes",
    must: true,
    codes: &[OIL_AXES],
    uses: "lubricant oil",
    how: "Printer off. Wipe the X rails and the Y and Z rods with a lint-free cloth, then put on lubricant oil and \
        move everything along to spread it. Never put grease on X or Y. If an idler pulley is noisy, oil that too.",
    ..USUAL
};

const H3C_Z: Job = Job {
    id: "z",
    name: "Grease the Z screws",
    must: true,
    codes: &[GREASE_Z],
    uses: "lubricant grease",
    how: "Clean the three screws and put on a thin layer of lubricant grease, then run the bed up and down. Afterwards \
        run Vibration Compensation in the printer's calibration.",
    ..USUAL
};

const H3C_BELTS: Job = Job {
    id: "belts",
    name: "Tension the belts",
    must: true,
    codes: LOOSE_BELT,
    how: "The printer checks them before it prints. Tension the X and Y belts as Bambu's wiki shows, then run \
        Vibration Compensation in the printer's calibration.",
    ..USUAL
};

const H3C_FILTER: Job = Job {
    id: "filter",
    name: "Replace the air filter",
    must: true,
    every: Every::Hours(1440),
    codes: &[FILTER_LOW],
    uses: "filter",
    how: "Bambu says after 1440 hours of printing.",
    ..USUAL
};

const H3C_RACK: Job = Job {
    id: "rack",
    name: "Oil the tool rack",
    every: Every::Days(90),
    codes: &[OIL_RACK],
    uses: "lubricant oil",
    how: "Wipe the rack's rods and put lubricant oil on them and on the bearings at both ends. How often is \
        printshop's suggestion, not Bambu's.",
    ..USUAL
};

const H3C_LOCK: Job = Job {
    id: "lock",
    name: "Grease the toolhead's lock",
    every: Every::Days(90),
    codes: &[OIL_RACK],
    uses: "toolhead",
    how: "Put Grease for Toolhead on the cam and the pin that hold a tool in place. The other grease won't do here. \
        How often is printshop's suggestion, not Bambu's.",
    ..USUAL
};

const H3C_TOOLS: Job = Job {
    id: "tools",
    name: "Wipe the tools' hotends",
    every: Every::Days(30),
    how: "Clean burnt plastic off each. Before TPU goes in a tool that printed something else, do a cold pull. How \
        often is printshop's suggestion, not Bambu's.",
    ..USUAL
};

const H3C_WHEEL: Job = Job {
    id: "wheel",
    name: "Clean the extruder wheel",
    every: Every::Days(90),
    how: "Clear out filament dust. Sooner if you see scraps or it slips. How often is printshop's suggestion, not \
        Bambu's.",
    ..USUAL
};

const H3C_CAMERAS: Job = Job {
    id: "cameras",
    name: "Wipe the cameras",
    every: Every::Days(90),
    how: "The live view, toolhead and BirdsEye cameras, with a soft dry cloth. How often is printshop's suggestion, \
        not Bambu's.",
    ..USUAL
};

const H3C_DUST: Job = Job {
    id: "dust",
    name: "Clean inside the chamber",
    every: Every::Days(30),
    how: "Pick out scraps, and wipe the part cooling, hotend and chamber fans. How often is printshop's suggestion, \
        not Bambu's.",
    ..USUAL
};

const H3C_TUBES: Job = Job {
    id: "tubes",
    name: "Check the tools' and AMS's tubes",
    every: Every::Days(60),
    uses: "ptfe|fep|tube",
    how: "A hot chamber can bend a tool's tube. Straighten it, or replace any that's bent for good, grooved or worn. \
        How often is printshop's suggestion, not Bambu's.",
    ..USUAL
};

const H3C_DRY: Job = Job {
    id: "dry",
    name: "Check the AMS's desiccant",
    every: Every::Days(30),
    uses: "desiccant",
    how: "It's in the box and in the dryer's lid. Dry or swap what's used up. How often is printshop's suggestion, not \
        Bambu's.",
    ..USUAL
};

const H3C_INLETS: Job = Job {
    id: "inlets",
    name: "Clean the AMS's inlets",
    every: Every::Days(180),
    uses: "lubricant grease",
    how: "Clear the dust out of each, and put lubricant grease on their five sets of gears. How often is printshop's \
        suggestion, not Bambu's.",
    ..USUAL
};

const H3C_DRYER: Job = Job {
    id: "dryer",
    name: "Dust the AMS's dryer",
    every: Every::Days(90),
    how: "Clean its fan, and lubricate the air flap's gears. How often is printshop's suggestion, not Bambu's.",
    ..USUAL
};

const P3C_BELTS: Job = Job {
    id: "belts",
    name: "Tension the belts",
    must: true,
    codes: LOOSE_BELT,
    how: "The printer checks them before it prints. Tension the X and Y belts as Bambu's wiki shows, then run \
        Vibration Compensation in the printer's calibration. If you fitted the Z tensioner's screws from the \
        toolbox, check the belts every 2 months.",
    ..USUAL
};

const P3C_CAMERAS: Job = Job {
    id: "cameras",
    name: "Wipe the cameras",
    every: Every::Days(90),
    how: "The live view camera, and the BirdsEye if you have one, with a soft dry cloth. How often is printshop's \
        suggestion, not Bambu's.",
    ..USUAL
};

const P3C_DUST: Job = Job {
    id: "dust",
    name: "Clean inside the chamber",
    every: Every::Days(30),
    how: "Pick out scraps, and wipe the part cooling and hotend fans and the one behind the filter. How often is \
        printshop's suggestion, not Bambu's.",
    ..USUAL
};

const P3C_DRY: Job = Job {
    id: "dry",
    name: "Check the AMS's desiccant",
    every: Every::Days(30),
    uses: "desiccant",
    how: "It's on both sides, and in the cover of the dry box if you have one. Dry or swap what's used up. How often \
        is printshop's suggestion, not Bambu's.",
    ..USUAL
};

const P3C_DRYER: Job = Job {
    id: "dryer",
    name: "Dust the AMS's dryer",
    every: Every::Days(90),
    needs: "dryer",
    how: "Clean the fan of the optional dryer. How often is printshop's suggestion, not Bambu's.",
    ..USUAL
};
