// The demo's made-up printshop: a hobbyist's shelf, printer and projects. Dates count back from when the page
// is opened, so it never looks stale.
import type {
  CareTask,
  CatalogColor,
  Part,
  Difference,
  PrintRating,
  PrintRun,
  ProjectStatus,
  Release,
  Spool,
  SpoolState,
  ModelId,
} from "../types";
import type { DemoPrint } from "./places";

const DAY = 86_400;
export const now = () => Math.floor(Date.now() / 1000);
export const daysAgo = (days: number) => now() - Math.round(days * DAY);
export const dateAgo = (days: number) => new Date((now() - days * DAY) * 1000).toLocaleDateString("en-CA");

// ── Filament ──

/** [material, color, grams left, state, grams on a full spool] */
type Row = [line: string, color: string, left: number, state: SpoolState, total?: number];

const SPOOLS: Row[] = [
  // What the projects are printed with, and the rest unlike the owner's real shelf, so the two aren't mixed up
  ["PLA Basic", "Sunflower Yellow", 720, "open"],
  ["PLA Basic", "Pink", 830, "open"],
  ["PLA Basic", "Purple", 675, "open"],
  ["PLA Basic", "Black", 870, "open"],
  ["PLA Translucent", "Orange", 640, "open"],
  ["PLA Matte", "Lemon Yellow", 750, "open"],
  ["PETG Matte", "Turquoise", 710, "open"],
  ["PLA Silk", "Purple", 880, "open"],
  ["PETG HF", "Forest Green", 760, "open"],
  ["PETG HF", "Lake Blue", 590, "open"],
  ["PETG HF", "Cream", 885, "open"],
  ["PETG HF", "Peanut Brown", 415, "open"],
  ["PLA Glow", "Glow Green", 160, "open"],
  ["PLA Marble", "White Marble", 610, "open"],
  ["PLA Marble", "Red Granite", 780, "open"],
  ["PLA Matte", "Sakura Pink", 520, "open"],
  ["PLA Matte", "Marine Blue", 885, "open"],
  ["PLA Matte", "Grass Green", 640, "open"],
  ["PLA Matte", "Mandarin Orange", 790, "open"],
  ["PLA Silk+", "Rose Gold", 690, "open"],
  ["PLA Silk+", "Candy Green", 845, "open"],
  ["PLA Sparkle", "Royal Purple Sparkle", 740, "open"],
  ["PLA Galaxy", "Nebulae", 810, "open"],
  ["PLA Silk", "Blue Hawaii", 670, "open"],
  ["PLA Silk", "Dawn Radiance", 930, "open"],
  ["PLA Metal", "Oxide Green Metallic", 720, "open"],
  ["PLA Wood", "Classic Birch", 455, "open"],
  ["PLA Wood", "Black Walnut", 900, "open"],
  ["PLA-CF", "Burgundy Red", 865, "open"],
  ["PLA Basic", "Jade White", 1000, "sealed"],
  ["PLA Basic", "Cobalt Blue", 1000, "sealed"],
  ["PETG HF", "Lime Green", 1000, "sealed"],
  ["Support for PLA", "White", 500, "sealed", 500],
  ["PLA Basic", "Turquoise", 1000, "ordered"],
  ["PLA Matte", "Plum", 1000, "ordered"],
  ["PLA Silk", "South Beach", 1000, "ordered"],
  ["PLA Metal", "Cobalt Blue Metallic", 1000, "ordered"],
  ["ABS", "Azure", 1000, "ordered"],
  ["TPU 95A HF", "Red", 1000, "ordered"],
  // Used up, and what some of the projects were printed with
  ["PLA Basic", "Red", 0, "finished"],
  ["PLA Basic", "Cyan", 0, "finished"],
  ["PLA Basic", "Gray", 0, "finished"],
  ["PLA Matte", "Terracotta", 0, "finished"],
  ["PLA Matte", "Bone White", 0, "finished"],
  ["PLA Matte", "Apple Green", 0, "finished"],
  ["PLA Matte", "Ice Blue", 0, "finished"],
  ["PLA Silk+", "Silver", 0, "finished"],
  ["PLA Silk+", "Gold", 0, "finished"],
];

export const spoolId = (line: string, color: string) => `${line} ${color}`.toLowerCase().replace(/\W+/g, "-");

/** What a full spool costs, in dollars: about what Bambu charges in the US. */
const PRICES: Record<string, number> = {
  "PLA Basic": 22.99,
  "PLA Matte": 22.99,
  "PLA Silk": 24.99,
  "PLA Silk+": 22.99,
  "PLA Galaxy": 24.99,
  "PLA Glow": 24.99,
  "PLA Marble": 24.99,
  "PLA Metal": 24.99,
  "PLA Sparkle": 24.99,
  "PLA Translucent": 24.99,
  "PLA Wood": 24.99,
  "PLA-CF": 34.99,
  "PETG HF": 22.99,
  "PETG Matte": 22.99,
  ABS: 22.99,
  "TPU 95A HF": 41.99,
  "Support for PLA": 34.99,
};

export function makeSpools(catalog: CatalogColor[]): Spool[] {
  const bambus = SPOOLS.map(([line, color, left, state, total = 1000]): Spool => {
    const official = catalog.find(c => c.line === line && c.name === color);
    return {
      id: spoolId(line, color),
      brand: "Bambu Lab",
      line,
      type: line.split(" ")[0],
      color,
      hex: official?.hex ?? ["#8A8F96"],
      clear: !!official?.clear,
      left,
      total,
      tare: null,
      state,
      refill: (state === "sealed" && color === "Jade White") || (state === "ordered" && color === "Plum"),
      place: "",
      price: PRICES[line] ?? null,
      link: "",
      opened: state === "open" ? dateAgo(12) : state === "finished" ? dateAgo(40) : "",
      dried: "",
      note: state === "ordered" ? "On its way." : "",
      loaded: "",
      loaded_in: "",
      tagged: true,
      in_bambu: state !== "ordered" && state !== "finished",
      in_print: false,
      finished: state === "finished" ? dateAgo(2) : "",
      empty: "",
    };
  });
  // Another brand's, with more than one color
  const other: Spool = {
    ...bambus[0],
    id: spoolId("eSUN PLA Silk", "Aurora"),
    brand: "eSUN",
    line: "PLA Silk",
    type: "PLA",
    color: "Aurora",
    hex: ["#F2703A", "#7B4BC4", "#1FA7A0"],
    clear: false,
    left: 760,
    price: 21.99,
    tagged: false,
    in_bambu: false,
  };
  return [...bambus, other];
}

/** The slot the demo's print comes from. A print in two colors takes the next one too. */
export const PRINT_SLOT = "0-2";
export const NEXT_SLOT = "0-3";

/** Which spool is in each AMS slot. The logo blends their colors in this order, here a rainbow from pink to purple. */
export const SLOTS: Record<string, string> = {
  "0-0": spoolId("PLA Basic", "Pink"),
  "0-1": spoolId("PLA Matte", "Lemon Yellow"),
  "0-2": spoolId("PETG Matte", "Turquoise"),
  "0-3": spoolId("PLA Silk", "Blue Hawaii"),
  "128-0": spoolId("PLA-CF", "Burgundy Red"), // the AMS HT, numbered from 128 as the printer does
};

// ── Equipment ──

const part = (id: string, fields: Pick<Part, "kind" | "name"> & Partial<Part>): Part => ({
  id,
  detail: "",
  size: "",
  material: "",
  surface: "",
  finish: "",
  qty: 1,
  low: null,
  state: "here",
  on: false,
  place: "",
  link: "",
  price: null,
  note: "",
  ...fields,
});

const CAME_WITH = "Came with the P2S Combo.";
const care = (id: string, name: string, fields: Partial<Part> = {}) =>
  part(id, { kind: "care", name, note: CAME_WITH, ...fields });
const hotend = (id: string, size: string, fields: Partial<Part> = {}) =>
  part(id, { kind: "nozzle", name: "Hotend", size, material: "Hardened steel", ...fields });
const plate = (id: string, name: string, fields: Partial<Part> = {}) => part(id, { kind: "plate", name, ...fields });

export const makeParts = (): Part[] => [
  part("printer", { kind: "gear", name: "Bambu Lab P2S", on: true, note: CAME_WITH }),
  part("ams", { kind: "gear", name: "AMS 2 Pro", on: true, note: CAME_WITH }),
  part("ams-ht", { kind: "gear", name: "AMS HT", on: true, note: "For drying, and the fussy filaments." }),
  plate("textured", "Textured PEI plate", { surface: "textured", on: true, note: CAME_WITH }),
  plate("smooth", "Smooth PEI plate", { surface: "smooth" }),
  plate("dual", "Dual-texture PEI plate", { surface: "textured", finish: "Dual-texture" }),
  plate("supertack", "Cool Plate SuperTack", { surface: "smooth" }),
  plate("engineering", "Engineering plate", { surface: "smooth", place: "Drawer" }),
  plate("starry", "3D Effect plate", { surface: "holographic", finish: "Starry" }),
  plate("galaxy", "3D Effect plate", { surface: "holographic", finish: "Galaxy", state: "wishlist" }),
  hotend("hotend-4", "0.4", { on: true, note: CAME_WITH }),
  hotend("hotend-2", "0.2", { material: "Stainless steel" }),
  hotend("hotend-6", "0.6"),
  hotend("hotend-8", "0.8", { qty: 2 }),
  hotend("hotend-wc", "0.4", { material: "Tungsten carbide", state: "ordered" }),
  hotend("hotend-hf", "0.4", { name: "High flow hotend", state: "wishlist" }),
  care("sock", "Silicone sock", { qty: 3, low: 1, fits: "P2S" }),
  care("cutter", "Filament cutter", { fits: "P2S" }),
  care("wiper", "Nozzle wiping pad", { qty: 1, low: 1, fits: "P2S" }),
  care("oil", "Lubricant oil"),
  care("grease", "Lubricant grease"),
  care("tube", "PTFE tube", { qty: 2, note: "" }),
  care("desiccant", "Silicone desiccant", { qty: 6, note: "" }),
  care("glue", "Glue stick", { qty: 0, note: "" }),
  care("pin", "Unclogging pin", { qty: 4, note: "" }),
  care("scraper", "Scraper", { note: "" }),
  part("adapter", { kind: "other", name: "AMS 2 Pro switching adapter" }),
  part("lights", { kind: "other", name: "Chamber light kit", state: "ordered" }),
];

// ── Maintenance ──

type Task = Omit<CareTask, "last" | "from" | "have"> & { have?: string[] };

const TASKS: Task[] = [
  {
    id: "xy",
    name: "Oil the X and Y rods",
    must: true,
    how: "Wipe the rods with a lint-free cloth, put on a little lubricant oil, then move the print head around by hand to spread it. Printer off and cool.",
    every: "month at how much you print now",
    left: 9,
    unit: "days",
    have: ["Lubricant oil"],
  },
  {
    id: "z",
    name: "Grease the Z screws",
    must: true,
    how: "Wipe the old grease and dust off the three lead screws, put on a thin layer of lubricant grease, and oil the smooth rods beside them. Then run the bed up and down a few times.",
    every: "3 months at how much you print now",
    left: 71,
    unit: "days",
    have: ["Lubricant grease"],
  },
  {
    id: "plate",
    name: "Wash the build plate",
    must: false,
    how: "Warm water and dish soap once it's cool, then don't touch the surface. Worth doing sooner if prints stop sticking.",
    every: "10 prints",
    left: 0,
    unit: "prints",
    count: 11,
  },
  {
    id: "tip",
    name: "Check nozzle and sock",
    must: false,
    how: "Look for burnt plastic on the nozzle, tears in the silicone sock, and a worn or clogged wiper. Check the filament cutter while you're there.",
    every: "month",
    left: 21,
    unit: "days",
    have: ["Silicone sock", "Nozzle wiping pad"],
  },
  {
    id: "dust",
    name: "Clear scraps, wipe fans",
    must: false,
    how: "Empty the purge chute, pick stray filament out of the chamber, and wipe the fans and vents.",
    every: "month",
    left: 24,
    unit: "days",
  },
  {
    id: "tubes",
    name: "Check AMS tubes",
    must: false,
    how: "Look for grooves, kinks or anything that drags. Bambu suggests new tubes about every two months in normal use, sooner with carbon fiber or other abrasive filament.",
    every: "2 months",
    left: 52,
    unit: "days",
  },
  {
    id: "dry",
    name: "Check AMS desiccant",
    must: false,
    how: "Orange beads are dry. Once most are dark purple, dry them at 80 to 90 °C (never above 100 °C) or swap them.",
    every: "month",
    left: 18,
    unit: "days",
  },
];

const P1S_TASKS: Task[] = [
  {
    id: "x",
    name: "Clean the X carbon rods",
    must: true,
    how: "Wipe each rod with isopropyl alcohol on a microfiber cloth until it comes away clean, moving the print head to reach all of both. Never put grease or oil on them.",
    every: "month",
    left: 12,
    unit: "days",
  },
  {
    id: "yz",
    name: "Clean the Y and Z rods",
    must: true,
    how: "Wipe them with isopropyl alcohol on a dust-free cloth, keeping it off the bearings, then put a thin, even coat of oil or grease back so they don't rust.",
    every: "month",
    left: 12,
    unit: "days",
  },
  {
    id: "rust",
    name: "Rust-proof the Y and Z rods",
    must: true,
    how: "Give the Y and Z rods their anti-rust coat of oil or grease: thin and even, with any drips on the bearings wiped up.",
    every: "3 months",
    left: 68,
    unit: "days",
  },
  {
    id: "z",
    name: "Grease the Z screws",
    must: true,
    how: "Clean the three lead screws, then with the bed home put on a thin coat of lubricating grease. Move the bed down, grease again, home it, and wipe off what builds up at the nuts.",
    every: "3 months",
    left: 68,
    unit: "days",
  },
  {
    id: "fans",
    name: "Check the cooling fans",
    must: true,
    how: "Printer off. Hold the blades still and blow dust off the auxiliary and hotend fans with compressed air.",
    every: "week",
    left: 4,
    unit: "days",
  },
  {
    id: "plate",
    name: "Wash the build plate",
    must: false,
    how: "Warm water and dish soap once it's cool, then don't touch the surface. Worth doing sooner if prints stop sticking. How often is printshop's suggestion, not Bambu's.",
    every: "10 prints",
    left: 7,
    unit: "prints",
    count: 3,
  },
  {
    id: "tip",
    name: "Check nozzle, sock and wiper",
    must: false,
    how: "Clean the nozzle if it's dirty or under-extruding, and replace a worn sock or damaged wiper. Blow out the extruder if there's dust on its yellow gear. Check the cutter's blade every 3 to 5 rolls. How often is printshop's suggestion, not Bambu's.",
    every: "month",
    left: 12,
    unit: "days",
  },
  {
    id: "tubes",
    name: "Check the PTFE tubes",
    must: false,
    how: "Replace them when they're clearly worn. Bambu suggests looking after about 10 rolls, or 5 of abrasive filament. How often is printshop's suggestion, not Bambu's.",
    every: "2 months",
    left: 33,
    unit: "days",
  },
  {
    id: "dry",
    name: "Check AMS desiccant",
    must: false,
    how: "Orange beads are dry. Once most are dark purple, dry them at 80 to 90 °C (never above 100 °C) or swap them. How often is printshop's suggestion, not Bambu's.",
    every: "month",
    left: 12,
    unit: "days",
  },
];

const OURS = " How often is printshop's suggestion, not Bambu's.";

const job = (id: string, name: string, how: string, days: number, must = false): Task => ({
  id,
  name,
  must,
  how: must ? how : how + OURS,
  every: days === 7 ? "week" : days === 30 ? "month" : `${days / 30} months`,
  left: Math.round(days * 0.6),
  unit: "days",
});

/** As A1 in server/rules/src/models/jobs.rs. */
const A1_TASKS: Task[] = [
  job("x", "Clean and oil the X rail", "Wipe the rail, oil it and slide the head along. Never grease.", 30, true),
  job("y", "Clean and oil the Y rails", "Wipe both rails, oil them and slide the bed back and forth.", 30, true),
  job("z", "Grease the Z screws", "Grease both lead screws and move the X axis up and down.", 90, true),
  job(
    "idlers",
    "Oil the idler pulleys",
    "A drop of oil on the X and Y idlers. Keep the head from sliding left.",
    90,
    true,
  ),
  job("heater", "Clean the hotend's heater", "Take off the sock and wipe the heater's face with alcohol.", 30, true),
  job("fans", "Check the cooling fans", "Clear dust from the part cooling and hotend fans.", 7, true),
  {
    ...job("plate", "Wash the build plate", "Warm water and dish soap once it's cool.", 30),
    every: "10 prints",
    left: 4,
    unit: "prints",
    count: 6,
  },
  job("tip", "Check sock, wipers and cutter", "Replace a torn sock or damaged wiper, and check the cutter.", 30),
  job("tubes", "Check the PTFE tubes", "Replace one that's clearly worn.", 60),
  job(
    "litetubes",
    "Replace the AMS lite's tubes",
    "Every two months, or monthly if it prints round the clock.",
    60,
    true,
  ),
  job("belts", "Check belt tension", "Do it when the printer says a belt is loose.", 180),
  job("dry", "Check AMS desiccant", "Orange beads are dry. Dry or swap dark purple ones.", 30),
  job("lite", "Clean the AMS lite", "Clear dust from the spool holders and filament hub, and tighten the claws.", 90),
];

/** As A1_MINI in server/rules/src/models/jobs.rs: the A1's, with its own rail, screw, pulley and fans. */
const A1_MINI_TASKS: Task[] = [
  ...A1_TASKS.filter(t => t.id === "x"),
  job("zrail", "Clean and oil the Z rail", "Oil the rail and its slider, then move the Z axis up and down.", 30, true),
  ...A1_TASKS.filter(t => t.id === "y"),
  job("z", "Grease the lead screw", "Grease the screw and its bottom bearing and move the X axis.", 90, true),
  job("idlers", "Oil the X idler pulley", "A drop of oil between the belt and the pulley.", 90, true),
  ...A1_TASKS.filter(t => !["x", "y", "z", "idlers"].includes(t.id)),
];

/** As X2D in server/rules/src/models/jobs.rs. The axes are the P2S's. */
const X2D_TASKS: Task[] = [
  ...TASKS.filter(t => t.id === "xy" || t.id === "z"),
  job("camera", "Clean the live view camera", "Wipe the lens, sooner if you print ABS.", 180, true),
  job("nozzles", "Clean both nozzles", "Heat them, take both off with gloves on, and wipe them and the heaters.", 30),
  job("dust", "Clean inside the chamber", "Brush out scraps and wipe the walls and fans.", 30),
  job("extruder", "Clean the main extruder", "Blow out debris and grease the gears.", 90),
  job("auxiliary", "Clean the auxiliary extruder", "Take it off the back, blow it out and grease the black gear.", 90),
  ...TASKS.filter(t => t.id === "plate"),
  job("tip", "Check wiper, socks and cutters", "Replace a damaged wiper or sock, and check the blades.", 30),
  job("filter", "Check the carbon filter", "Replace it when it's heavily soiled.", 90),
  job("tubes", "Check the auxiliary and AMS tubes", "Replace one that's grooved, kinked or worn.", 60),
  ...TASKS.filter(t => t.id === "dry"),
];

const asked = (id: string, name: string, how: string, have: string[] = []): Task => ({
  id,
  name,
  must: true,
  how,
  every: "",
  left: null,
  unit: "asked",
  have,
});

/** As H3C in server/rules/src/models/jobs.rs. */
const H3C_TASKS: Task[] = [
  asked("axes", "Oil the X, Y and Z axes", "Wipe the rails and rods, then oil them. Never grease X or Y.", [
    "Lubricant oil",
  ]),
  asked("z", "Grease the Z screws", "Clean the three screws, grease them thinly and run the bed up and down.", [
    "Lubricant grease",
  ]),
  asked("belts", "Tension the belts", "The printer checks them before it prints."),
  {
    id: "filter",
    name: "Replace the air filter",
    must: true,
    how: "Bambu says after 1440 hours of printing.",
    every: "1440 hours of printing",
    left: 1296,
    unit: "hours",
    count: 144,
  },
  job("rack", "Oil the tool rack", "Oil its rods, and the bearings at both ends.", 90),
  job("lock", "Grease the toolhead's lock", "Put Grease for Toolhead on the cam and the pin that hold a tool.", 90),
  job("tools", "Wipe the tools' hotends", "Clean burnt plastic off each.", 30),
  job("wheel", "Clean the extruder wheel", "Clear out filament dust.", 90),
  job("cameras", "Wipe the cameras", "With a soft dry cloth.", 90),
  job("dust", "Clean inside the chamber", "Pick out scraps, and wipe the fans.", 30),
  { ...TASKS.find(t => t.id === "plate")!, left: 4, count: 6 },
  job("tubes", "Check the tools' and AMS's tubes", "Replace one that's bent for good, grooved or worn.", 60),
  job("dry", "Check the AMS's desiccant", "It's in the box and in the dryer's lid.", 30),
  job("inlets", "Clean the AMS's inlets", "Clear the dust out, and grease their gears.", 180),
  job("dryer", "Dust the AMS's dryer", "Clean its fan, and lubricate the air flap's gears.", 90),
];

const ALL_TASKS: Record<ModelId, typeof TASKS> = {
  P2S: TASKS,
  P1S: P1S_TASKS,
  A1: A1_TASKS,
  "A1 mini": A1_MINI_TASKS,
  X2D: X2D_TASKS,
  H3C: H3C_TASKS,
  // without the optional dryer
  P3C: H3C_TASKS.filter(t => t.id !== "inlets" && t.id !== "dryer"),
};

export const makeTasks = (model: ModelId): CareTask[] =>
  ALL_TASKS[model].map(t => ({
    last: 0,
    from: daysAgo(21),
    have: [],
    ...t,
  }));

// ── Projects ──

/** One print: days ago, how it ended and how long it took in hours. */
export const run = (name: string, ago: number, hours: number, result: PrintRun["result"] = "finished"): PrintRun => ({
  id: `${name}-${ago}`,
  name,
  started: daysAgo(ago),
  ended: daysAgo(ago) + hours * 3600,
  result,
  used: null,
});

export interface DemoFile {
  file: string;
  note?: string;
  result?: PrintRating;
  by?: string;
  current?: boolean;
  layer?: string;
  /** What differs from the one listed before it. */
  changes?: Difference[];
  /** [material, hex] */
  filaments: [string, string][];
  plates?: number;
  /** Days ago it was printed. */
  printed?: number[];
}

export interface DemoProject {
  id: string;
  status: ProjectStatus;
  notes?: string;
  favorite?: boolean;
  /** How many days ago it last changed. */
  age: number;
  /** The files of each piece, oldest first. */
  pieces: [name: string, files: DemoFile[]][];
}

const pla = (hex: string): [string, string] => ["PLA Basic", hex];
const matte = (hex: string): [string, string] => ["PLA Matte", hex];
const silk = (hex: string): [string, string] => ["PLA Silk+", hex];

const BLACK = pla("#000000");
const WHITE = pla("#FFFFFF");
const GRAY = pla("#8E9089");
const RED = pla("#C12E1F");
const SUNFLOWER = pla("#FEC600");
const PINK = pla("#F55A74");
const PURPLE = pla("#5E43B7");
const TURQUOISE = pla("#00B1B7");
const BLUE = pla("#0086D6");
const APPLE = matte("#C2E189");
const ICE = matte("#A3D8E1");
const LILAC = matte("#AE96D4");
const TERRACOTTA = matte("#B15533");
const BONE = matte("#CBC6B8");

export const PROJECTS: DemoProject[] = [
  {
    id: "ripple vase",
    status: "active",
    notes: "A twisted vase for dried stems, on a saucer to match.",
    favorite: true,
    age: 0.1,
    pieces: [
      [
        "ripple vase",
        [
          {
            file: "ripple_vase.3mf",
            note: "Vase mode, one wall.",
            result: "good",
            filaments: [["PETG Matte", "#00C7B1"]],
            printed: [3],
          },
        ],
      ],
      ["saucer", [{ file: "saucer.3mf", result: "good", filaments: [BLACK], printed: [4] }]],
    ],
  },
  {
    id: "headphone stand",
    status: "active",
    notes: "The wide base stopped the wobble. Next: a hook for the cable.",
    age: 1,
    pieces: [
      [
        "headphone stand",
        [
          {
            file: "headphone_stand.3mf",
            note: "Tips over with heavy headphones.",
            result: "failed",
            filaments: [BLACK],
            printed: [6],
          },
          {
            file: "headphone_stand_wide.3mf",
            note: "A wider base and more walls.",
            result: "good",
            by: "Claude",
            current: true,
            filaments: [PURPLE, SUNFLOWER],
            changes: [
              ["Model data", "", "changed"],
              ["Walls", "2", "4"],
            ],
            printed: [1],
          },
        ],
      ],
    ],
  },
  {
    id: "Games/marble run",
    status: "paused",
    notes: "The first tower works. Waiting on more turquoise before the second.",
    age: 8,
    pieces: [["marble tower", [{ file: "marble_tower.3mf", result: "ok", filaments: [TURQUOISE, SUNFLOWER] }]]],
  },
  {
    id: "Games/dice tower",
    status: "done",
    favorite: true,
    age: 2,
    pieces: [["dice tower", [{ file: "dice_tower.3mf", result: "good", filaments: [GRAY, PURPLE], printed: [2] }]]],
  },
  {
    id: "Gifts/lighthouse",
    status: "done",
    notes: "For the bathroom shelf. A tea light fits in the lantern.",
    age: 4,
    pieces: [
      ["lighthouse", [{ file: "lighthouse.3mf", result: "good", filaments: [RED, WHITE, SUNFLOWER], printed: [5] }]],
    ],
  },
  {
    id: "toy rocket",
    status: "done",
    age: 5,
    pieces: [
      [
        "rocket",
        [
          { file: "rocket.3mf", result: "good", filaments: [WHITE, RED, BLUE], printed: [9] },
          {
            file: "rocket_silk.3mf",
            note: "A shiny one for the birthday.",
            filaments: [silk("#C8C8C8"), silk("#F4A925"), PURPLE],
            layer: "0.16",
            changes: [["Layer height", "0.2 mm", "0.16 mm"]],
            printed: [7],
          },
        ],
      ],
    ],
  },
  {
    id: "succulent pot",
    status: "done",
    age: 6,
    pieces: [
      [
        "facet pot",
        [
          { file: "facet_pot.3mf", result: "good", filaments: [PINK], printed: [10] },
          { file: "facet_pot_five_sides.3mf", filaments: [ICE], printed: [8] },
        ],
      ],
    ],
  },
  {
    id: "Kitchen/herb markers",
    status: "done",
    age: 9,
    pieces: [
      ["basil", [{ file: "basil.3mf", filaments: [TERRACOTTA, WHITE], printed: [11] }]],
      ["mint", [{ file: "mint.3mf", filaments: [APPLE, BLACK], printed: [11.5] }]],
    ],
  },
  {
    id: "Games/chess set",
    status: "active",
    notes: "Rook, bishop and pawns so far. Knights need supports.",
    age: 3,
    pieces: [
      ["rook", [{ file: "rook.3mf", result: "good", filaments: [BONE], layer: "0.16", printed: [6.5] }]],
      ["bishop", [{ file: "bishop.3mf", filaments: [BONE], layer: "0.16", printed: [4.5] }]],
      ["pawn", [{ file: "pawn.3mf", result: "good", filaments: [TERRACOTTA], layer: "0.16", printed: [3.5] }]],
    ],
  },
  {
    id: "phone dock",
    status: "done",
    age: 11,
    pieces: [["phone dock", [{ file: "phone_dock.3mf", result: "good", filaments: [BONE], printed: [12] }]]],
  },
  {
    id: "Gifts/For Leo/castle pencil cup",
    status: "done",
    age: 13,
    pieces: [["castle cup", [{ file: "castle_cup.3mf", result: "good", filaments: [TURQUOISE], printed: [13] }]]],
  },
  {
    id: "Kitchen/cookie cutters",
    status: "done",
    notes: "Wash by hand. PLA goes soft in the dishwasher.",
    age: 15,
    pieces: [
      ["star cutter", [{ file: "star_cutter.3mf", filaments: [RED], printed: [14] }]],
      ["heart cutter", [{ file: "heart_cutter.3mf", filaments: [PINK], printed: [14.5] }]],
      ["both cutters", [{ file: "both_cutters.3mf", filaments: [RED, PINK], plates: 2 }]],
    ],
  },
  {
    id: "Gifts/For Leo/door sign",
    status: "done",
    age: 10,
    pieces: [["door sign", [{ file: "door_sign.3mf", result: "good", filaments: [BLUE, WHITE], printed: [10.5] }]]],
  },
  {
    id: "Gifts/For Mia/door sign",
    status: "idea",
    notes: "Like Leo's, in pink.",
    age: 10.2,
    pieces: [["door sign", [{ file: "door_sign.3mf", filaments: [PINK, WHITE] }]]],
  },
  {
    id: "moon lantern",
    status: "idea",
    notes: "One wall, so a light inside shows the craters.",
    age: 0.5,
    pieces: [["moon", [{ file: "moon.3mf", filaments: [WHITE] }]]],
  },
  {
    id: "robot buddy",
    status: "idea",
    notes: "Could the arms be print-in-place?",
    age: 2.5,
    pieces: [["robot", [{ file: "robot.3mf", filaments: [ICE, BLACK] }]]],
  },
  {
    id: "bird feeder",
    status: "idea",
    notes: "Needs PETG if it lives outside.",
    age: 7,
    pieces: [["bird feeder", [{ file: "bird_feeder.3mf", filaments: [APPLE, TERRACOTTA] }]]],
  },
  {
    id: "mountain bookends",
    status: "idea",
    age: 12,
    pieces: [["bookends", [{ file: "bookends.3mf", filaments: [PURPLE, WHITE] }]]],
  },
  {
    id: "Games/gear fidget",
    status: "idea",
    age: 16,
    pieces: [["gears", [{ file: "gears.3mf", filaments: [SUNFLOWER, BLACK] }]]],
  },
  {
    id: "pocket whale",
    status: "idea",
    age: 19,
    pieces: [["whale", [{ file: "whale.3mf", filaments: [BLUE, WHITE] }]]],
  },
  {
    id: "Gifts/For Mia/ring dish",
    status: "idea",
    notes: "A present, maybe in silk.",
    age: 22,
    pieces: [["ring dish", [{ file: "ring_dish.3mf", filaments: [LILAC] }]]],
  },
];

/** A print whose name says too little to know its file. */
export const UNMATCHED = { ...run("rook_tall_plate_1", 12, 3), id: "unmatched" };

/** Prints from before the ones in the projects: days ago, grams, material and color, and the file if it was one of these. */
export const EARLIER: [ago: number, grams: number, line: string, color: string, file?: string][] = [
  [20, 90, "PETG Matte", "Turquoise", "ripple vase/ripple_vase.3mf"],
  [24, 95, "PLA Basic", "Sunflower Yellow"],
  [31, 240, "PETG HF", "Peanut Brown"],
  [37, 130, "PLA Basic", "Pink"],
  [44, 85, "", ""],
  [52, 210, "PETG HF", "Lake Blue"],
  [63, 320, "PLA Basic", "Purple", "Games/marble run/funnel.3mf"],
  [71, 200, "PETG Matte", "Turquoise", "ripple vase/ripple_vase.3mf"],
  [80, 150, "PETG HF", "Lake Blue"],
  [96, 190, "PLA Basic", "Sunflower Yellow"],
  [109, 120, "PLA Matte", "Grass Green"],
  [126, 230, "PLA Matte", "Grass Green"],
  [133, 90, "PLA Wood", "Classic Birch"],
];

/** The file that's "printing" while the demo is open. */
export const PRINTING: DemoPrint = { path: "ripple vase/ripple_vase.3mf", minutes: 95, layers: 420, done: 0.34 };
/** For the scene where a later plate of a file is printing. */
export const SECOND_PLATE: DemoPrint = {
  path: "Kitchen/cookie cutters/both_cutters.3mf",
  minutes: 40,
  layers: 70,
  done: 0.62,
  plate: 2,
};
/** What the printers that are added print, one each. */
export const MORE_PRINTS: DemoPrint[] = [
  { path: "Games/chess set/bishop.3mf", minutes: 74, layers: 310, done: 0.71 },
  { path: "Gifts/lighthouse/lighthouse.3mf", minutes: 160, layers: 640, done: 0.12 },
  { path: "moon lantern/moon.3mf", minutes: 210, layers: 500, done: 0.52 },
];

// ── Updates ──

/** The release this was built from, filled in by vite.config.ts. */
declare global {
  const DEMO_VERSION: string;
}
export const VERSION = DEMO_VERSION;
const [major, minor, patch] = VERSION.split(".").map(Number);

/** Made up, like everything here, so their numbers come after whichever version this is. */
export const RELEASES: Release[] = [
  {
    version: `${major}.${minor + 1}.0`,
    date: dateAgo(1),
    big: false,
    url: "",
    notes: `Shelves can be **sorted by color**, and drying reminders know which filament needs them.

## New

- **Sort by color.** A shelf can go from light to dark. Choose it above the shelves.
- **Drying reminders.** Spools that soak up water say when they were last dried.

## Better

- The desk opens faster on older phones.
- Searching finds a spool by its order number.`,
  },
  {
    version: `${major}.${minor}.${patch + 1}`,
    date: dateAgo(9),
    big: false,
    url: "",
    notes: `## Fixed

- A sealed spool no longer counts as running low.
- Photos taken sideways are shown upright.`,
  },
];
