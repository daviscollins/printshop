// The demo's made-up printshop: a hobbyist's shelf, printer and projects. Dates count back from when the page
// is opened, so it never looks stale.
import type { CareTask, CatalogColor, Part, PrintRating, PrintRun, ProjectStatus, Spool, SpoolState } from "../types";

const DAY = 86_400;
export const now = () => Math.floor(Date.now() / 1000);
export const daysAgo = (days: number) => now() - Math.round(days * DAY);
export const dateAgo = (days: number) => new Date((now() - days * DAY) * 1000).toLocaleDateString("en-CA");

// ── Filament ──

/** [material, color, grams left, state, grams on a full spool] */
type Row = [line: string, color: string, left: number, state: SpoolState, total?: number];

const SPOOLS: Row[] = [
  ["PLA Basic", "Sunflower Yellow", 720, "open"],
  ["PLA Basic", "Pink", 830, "open"],
  ["PLA Basic", "Purple", 675, "open"],
  ["PLA Basic", "Black", 870, "open"],
  ["PLA Translucent", "Orange", 640, "open"],
  ["PLA Galaxy", "Nebulae", 910, "open"],
  ["PETG Basic", "White", 780, "open"],
  ["PETG Basic", "Black", 590, "open"],
  ["PETG Basic", "Navy Blue", 760, "open"],
  ["PETG Basic", "Yellow", 885, "open"],
  ["PETG Matte", "White", 415, "open"],
  ["PETG Basic", "Red", 935, "open"],
  ["PLA Silk+", "White", 690, "open"],
  ["PLA Translucent", "Teal", 820, "open"],
  ["PETG Translucent", "Clear", 160, "open"],
  ["PLA Translucent", "Light Jade", 1000, "open"],
  ["PLA Silk+", "Silver", 540, "open"],
  ["PLA Basic", "Gray", 955, "open"],
  ["PLA Matte", "Apple Green", 1000, "sealed"],
  ["PLA Matte", "Ice Blue", 1000, "sealed"],
  ["PLA Matte", "Lilac Purple", 1000, "sealed"],
  ["PLA Silk+", "Titan Gray", 1000, "sealed"],
  ["PLA Basic", "Bright Green", 1000, "sealed"],
  ["Support for PLA/PETG", "Nature", 500, "sealed", 500],
  ["PLA-CF", "Lava Gray", 1000, "sealed"],
  ["PLA Basic", "Jade White", 1000, "sealed"],
  ["PLA Silk Multi-Color", "Blue Hawaii", 1000, "ordered"],
  ["TPU for AMS", "Neon Green", 1000, "ordered"],
  ["PLA Matte", "Dark Blue", 1000, "ordered"],
  ["PLA Basic", "Magenta", 1000, "ordered"],
  ["PLA Matte", "Dark Red", 1000, "ordered"],
  ["PLA Matte", "Nardo Gray", 1000, "ordered"],
  ["PLA Matte", "Charcoal", 1000, "ordered"],
  ["PLA Translucent", "Lavender", 1000, "ordered"],
  ["ABS-GF", "Orange", 1000, "ordered"],
  ["PLA-CF", "Matcha Green", 1000, "ordered"],
  ["PLA Basic", "Turquoise", 1000, "ordered"],
];

export const spoolId = (line: string, color: string) => `${line} ${color}`.toLowerCase().replace(/\W+/g, "-");

export function makeSpools(catalog: CatalogColor[]): Spool[] {
  return SPOOLS.map(([line, color, left, state, total = 1000]) => {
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
      place: "",
      price: null,
      link: "",
      opened: state === "open" ? dateAgo(12) : "",
      dried: "",
      note: state === "ordered" ? "On its way." : "",
      loaded: "",
      tagged: true,
      in_bambu: state !== "ordered",
    };
  });
}

/** Which spool is in each AMS slot. The logo blends their colors in this order, here from yellow to purple. */
export const SLOTS: Record<string, string> = {
  "0-0": spoolId("PLA Basic", "Sunflower Yellow"),
  "0-1": spoolId("PLA Translucent", "Orange"),
  "0-2": spoolId("PLA Basic", "Pink"),
  "0-3": spoolId("PLA Basic", "Purple"),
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
const care = (id: string, name: string) => part(id, { kind: "care", name, note: CAME_WITH });
const hotend = (id: string, size: string, fields: Partial<Part> = {}) =>
  part(id, { kind: "nozzle", name: "Hotend", size, material: "Hardened steel", ...fields });

export const makeParts = (): Part[] => [
  part("printer", { kind: "gear", name: "Bambu Lab P2S", on: true, note: CAME_WITH }),
  part("ams", { kind: "gear", name: "AMS 2 Pro", on: true, note: CAME_WITH }),
  part("textured", { kind: "plate", name: "Textured PEI plate", surface: "textured", on: true, note: CAME_WITH }),
  part("starry", { kind: "plate", name: "3D Effect plate", surface: "holographic", finish: "Starry" }),
  part("dual", {
    kind: "plate",
    name: "Dual-texture PEI plate",
    surface: "textured",
    finish: "Smooth / Textured PEI",
    state: "ordered",
  }),
  hotend("hotend-4", "0.4", { on: true, note: CAME_WITH }),
  hotend("hotend-2", "0.2", { state: "ordered" }),
  hotend("hotend-6", "0.6", { state: "ordered" }),
  hotend("hotend-wc", "0.4", { material: "Tungsten carbide", state: "ordered" }),
  care("sock", "Silicone sock"),
  care("cutter", "Filament cutter"),
  care("wiper", "Nozzle wiping pad"),
  care("oil", "Lubricant oil"),
  care("grease", "Lubricant grease"),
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

export const makeTasks = (): CareTask[] => TASKS.map(t => ({ last: 0, from: daysAgo(21), have: [], ...t }));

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

export interface DemoVersion {
  file: string;
  /** What sets it apart from the part's other versions. */
  label?: string;
  note?: string;
  result?: PrintRating;
  by?: string;
  current?: boolean;
  layer?: string;
  changes?: [what: string, was: string, is: string][];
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
  parts: [name: string, versions: DemoVersion[]][];
}

const pla = (hex: string): [string, string] => ["PLA Basic", hex];
const petg = (hex: string): [string, string] => ["PETG Basic", hex];
const silk = (hex: string): [string, string] => ["PLA Silk+", hex];
const CLEAR: [string, string] = ["PETG Translucent", "#D5D5D5"];

export const PROJECTS: DemoProject[] = [
  {
    id: "mini planter",
    status: "active",
    notes: "A twisted vase with a drop-in pot.",
    favorite: true,
    age: 0.1,
    parts: [
      [
        "wavy planter",
        [
          {
            file: "wavy_planter.3mf",
            note: "The planter, printed in vase mode.",
            result: "good",
            filaments: [["PLA Translucent", "#FF6A13"]],
            printed: [3],
          },
        ],
      ],
      [
        "inner pot",
        [
          {
            file: "inner_pot.3mf",
            note: "Slight stringing at the center; otherwise the one to keep.",
            result: "ok",
            filaments: [CLEAR],
            printed: [4],
          },
        ],
      ],
    ],
  },
  {
    id: "tube squeezer",
    status: "active",
    notes: "Keep the key and teeth as they are. Only the body changes.",
    age: 1,
    parts: [
      [
        "tube squeezer",
        [
          { file: "tube_squeezer.3mf", note: "The first design.", result: "ok", filaments: [pla("#FFFFFF")] },
          {
            file: "tube_squeezer_silk.3mf",
            label: "silk, slow walls",
            note: "Slower outer walls for Silk+. Still came out rough on the curve.",
            result: "failed",
            filaments: [silk("#C8C8C8"), silk("#FFFFFF")],
            changes: [["Outer wall speed", "200 mm/s", "50 mm/s"]],
            printed: [5],
          },
          {
            file: "tube_squeezer_45deg.3mf",
            label: "finer teeth",
            note: "0.16 mm layers and more teeth on the key.",
            filaments: [silk("#C8C8C8"), silk("#FFFFFF")],
            layer: "0.16",
            changes: [
              ["Model data", "", "changed"],
              ["Layer height", "0.2 mm", "0.16 mm"],
            ],
          },
          {
            file: "tube_squeezer_flat.3mf",
            label: "flat body",
            note: "A flat-sided body, which prints a lot better.",
            result: "good",
            by: "Claude",
            current: true,
            filaments: [silk("#C8C8C8"), silk("#FFFFFF")],
            changes: [
              ["Model data", "", "changed"],
              ["Layer height", "0.16 mm", "0.2 mm"],
            ],
            printed: [1],
          },
        ],
      ],
    ],
  },
  {
    id: "fidget hexagon",
    status: "done",
    notes: "Printed on the holographic plate. v1 is all black; v2 has Galaxy Nebulae and more walls.",
    favorite: true,
    age: 2,
    parts: [
      [
        "fidget hexagon",
        [
          { file: "fidget_hexagon.3mf", result: "ok", filaments: [pla("#000000")], printed: [6] },
          {
            file: "fidget_hexagon_v2.3mf",
            label: "solid rings",
            note: "Tiles filled with hexagon rings to close the gaps.",
            result: "good",
            current: true,
            filaments: [["PLA Galaxy", "#424379"]],
            changes: [["Walls", "2", "8"]],
            printed: [2, 2.5],
          },
        ],
      ],
    ],
  },
  {
    id: "puppy figure",
    status: "done",
    age: 4,
    parts: [
      [
        "puppy",
        [
          {
            file: "puppy_faceted.3mf",
            label: "faceted",
            note: "The original low-poly model.",
            filaments: [pla("#8E9089")],
            layer: "0.28",
          },
          { file: "puppy_smooth.3mf", label: "smooth", filaments: [pla("#8E9089")], printed: [8] },
          { file: "puppy_smooth_white.3mf", label: "white", result: "good", filaments: [pla("#FFFFFF")], printed: [7] },
          { file: "puppy_smooth_black.3mf", label: "black", filaments: [pla("#000000")], layer: "0.16" },
        ],
      ],
    ],
  },
  {
    id: "toy car shelf",
    status: "done",
    age: 5,
    parts: [
      [
        "hexagons",
        [
          { file: "hexagons.3mf", label: "open", filaments: [petg("#001489")], printed: [9] },
          { file: "hexagons_red.3mf", label: "accent", filaments: [petg("#D6001C")], printed: [9.5] },
        ],
      ],
      [
        "display stand",
        [
          { file: "display_stand.3mf", label: "2 tiers", filaments: [pla("#000000")] },
          { file: "display_stand_3_tiers.3mf", label: "3 tiers", current: true, filaments: [pla("#000000")] },
        ],
      ],
      ["nameplate", [{ file: "nameplate.3mf", filaments: [petg("#FCE300")], printed: [8.5] }]],
    ],
  },
  {
    id: "wobbly eggs",
    status: "done",
    age: 6,
    parts: [
      ["egg carton", [{ file: "egg_carton.3mf", filaments: [["PLA Matte", "#C2E189"]], printed: [11] }]],
      ["egg shell", [{ file: "egg_shell.3mf", filaments: [pla("#FFFFFF")], printed: [10] }]],
      ["fried egg", [{ file: "fried_egg.3mf", filaments: [pla("#FFFFFF"), petg("#FCE300")], printed: [10.5] }]],
    ],
  },
  {
    id: "AMS desiccant pods",
    status: "done",
    age: 9,
    parts: [["lattice pod", [{ file: "lattice_pod.3mf", result: "good", filaments: [pla("#8E9089")], printed: [13] }]]],
  },
  {
    id: "cable spine",
    status: "done",
    age: 10,
    parts: [
      ["stack", [{ file: "spine_stack.3mf", result: "good", filaments: [CLEAR], printed: [12] }]],
      ["segment", [{ file: "spine_segment.3mf", filaments: [CLEAR] }]],
      ["base", [{ file: "spine_base.3mf", result: "good", filaments: [pla("#000000")] }]],
    ],
  },
  {
    id: "ribbed pot",
    status: "done",
    age: 14,
    parts: [["ribbed pot", [{ file: "ribbed_pot.3mf", filaments: [["PLA Translucent", "#009FA1"]] }]]],
  },
  {
    id: "scoop bucket",
    status: "done",
    age: 15,
    parts: [["scoop bucket", [{ file: "scoop_bucket.3mf", filaments: [pla("#BECF00"), pla("#000000")] }]]],
  },
  {
    id: "spiky ball",
    status: "idea",
    age: 18,
    parts: [
      [
        "spiky ball",
        [
          {
            file: "spiky_ball.3mf",
            filaments: [
              ["PLA Matte", "#AE96D4"],
              ["PLA Matte", "#A3D8E1"],
            ],
          },
        ],
      ],
    ],
  },
];

/** The file that's "printing" while the demo is open. */
export const PRINTING = { path: "mini planter/wavy_planter.3mf", minutes: 95, layers: 420 };
