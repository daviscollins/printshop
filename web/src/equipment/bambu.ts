// Bambu's own hardware, by what it fits, so adding some is a matter of picking it.
// Names are the ones orders/accessories.rs gives them, so what's added by hand and what's imported count as the same thing.
import { FIRST, hotendsOf, modelOf, plateBed } from "../lib/models";
import type { ModelId, Part, PartKind } from "../types";

export type Product = Pick<Part, "kind" | "name" | "size" | "material" | "surface" | "finish" | "for_thick"> & {
  /** What it's for, in a few words. */
  about: string;
  /** The printers it fits, when not all of them. */
  models?: ModelId[];
  /** It's only for the boxed AMS units, or only for a lite. */
  needs?: "boxed" | "lite";
};

const product = (kind: PartKind, name: string, about = "", more: Partial<Product> = {}): Product => ({
  kind,
  name,
  about,
  size: "",
  material: "",
  surface: "",
  finish: "",
  ...more,
});

// ── Hotends. On the P2S the nozzle is part of the hotend, so they're one thing. ──

export type Flow = "standard" | "high";
export interface HotendChoice {
  size: string;
  material: string;
  flow: Flow;
}

export const HOTEND_SIZES: Record<string, string> = {
  "0.2": "Fine detail",
  "0.4": "Everyday",
  "0.6": "Faster",
  "0.8": "Big and quick",
};
export const HOTEND_MATERIALS: Record<string, string> = {
  "Stainless steel": "Plain filament only",
  "Hardened steel": "Carbon and glass fiber too",
  "Tungsten carbide": "Lasts longest",
};
export const FLOWS: Record<Flow, string> = { standard: "Standard", high: "High flow" };

const isSold = ({ size, material, flow }: HotendChoice, model: string) => {
  const sold = modelOf(model)?.hotends;
  return !!sold?.materials[size]?.includes(material) && (flow === "standard" || sold.highFlow.includes(size));
};

export const materialsFor = (size: string, model: string = FIRST) =>
  Object.keys(HOTEND_MATERIALS).filter(material => isSold({ size, material, flow: "standard" }, model));
export const flowsFor = (size: string, model: string = FIRST) =>
  (Object.keys(FLOWS) as Flow[]).filter(flow =>
    materialsFor(size, model).some(material => isSold({ size, material, flow }, model)),
  );
/** What's worth showing at all: a material or flow that no size of this model comes in isn't. */
export const soldFor = (model: string) => {
  const sizes = Object.keys(HOTEND_SIZES);
  return {
    materials: Object.keys(HOTEND_MATERIALS).filter(m => sizes.some(size => materialsFor(size, model).includes(m))),
    flows: (Object.keys(FLOWS) as Flow[]).filter(f => sizes.some(size => flowsFor(size, model).includes(f))),
  };
};

/** Another size, with the rest changed only if that size isn't sold that way. */
export function withSize(choice: HotendChoice, size: string, model: string = FIRST): HotendChoice {
  const materials = materialsFor(size, model);
  const flows = flowsFor(size, model);
  return {
    size,
    material: materials.includes(choice.material) ? choice.material : materials[0],
    flow: flows.includes(choice.flow) ? choice.flow : flows[0],
  };
}

export const hotend = ({ size, material, flow }: HotendChoice) =>
  product("nozzle", flow === "high" ? "High flow hotend" : "Hotend", "", { size, material });

// ── Everything that's picked from a list ──

export const EFFECT_PLATE = "3D Effect plate";
export const PATTERNS = ["Starry", "Galaxy", "Diamond", "Carbon fiber"];

/** The printers without a rack of tools. */
const ONE_TOOL: ModelId[] = ["P2S", "P1S", "A1", "A1 mini", "X2D"];
const RACKED: ModelId[] = ["H3C", "P3C"];
const steel = { size: "0.4", material: "Hardened steel", models: RACKED };

export const PRODUCTS: Partial<Record<PartKind, Product[]>> = {
  plate: [
    product("plate", "Textured PEI plate", "The one it came with", { surface: "textured" }),
    product("plate", "Smooth PEI plate", "Glossy undersides", { surface: "smooth", models: ONE_TOOL }),
    product("plate", "Dual-texture PEI plate", "Smooth and textured sides", {
      surface: "textured",
      finish: "Dual-texture",
      models: [...ONE_TOOL, "P3C"],
    }),
    product("plate", "Cool Plate SuperTack", "Extra grip for PLA", {
      surface: "smooth",
      models: ["P2S", "P1S", "A1", "X2D", ...RACKED],
    }),
    product("plate", "Engineering plate", "Hotter materials", {
      surface: "smooth",
      models: ["P2S", "P1S", "A1", "X2D", ...RACKED],
    }),
    product("plate", EFFECT_PLATE, "Patterned undersides", {
      surface: "holographic",
      finish: PATTERNS[0],
      models: [...ONE_TOOL, "P3C"],
    }),
  ],
  tool: [
    product("tool", "PrintTool", "For 1.75 mm filament", steel),
    product("tool", "PrintTool", "For 2.85 mm filament", { ...steel, for_thick: true }),
  ],
  gear: [
    product("gear", "AMS lite", "Four spools, open"),
    product("gear", "AMS 2 Pro", "Four spools"),
    product("gear", "AMS", "Four spools, no drying"),
    product("gear", "AMS HT", "One spool, dries hotter"),
  ],
  care: (
    [
      ["Silicone sock", { models: ONE_TOOL }],
      ["Nozzle wiping pad"],
      ["Purge wiper", { models: ["A1", "A1 mini", "X2D"] }],
      ["Flow blocker", { models: ["X2D", ...RACKED] }],
      ["Filament cutter", { models: ONE_TOOL }],
      ["Unclogging pin"],
      ["PTFE tube"],
      ["FEP tube", { models: RACKED }],
      ["Lubricant oil"],
      ["Lubricant grease"],
      ["Grease for Toolhead", { models: RACKED }],
      ["Nozzle cleaning sponge", { models: ["A1", "A1 mini"] }],
      ["Cleaning wipes", { models: ["A1", "A1 mini"] }],
      ["Glue stick"],
      ["Liquid glue"],
      ["Scraper"],
      ["Air filter", { models: ["P2S", "P1S", "X2D", ...RACKED] }],
      ["Desiccant", { needs: "boxed" }],
      ["Silicone desiccant", { needs: "boxed" }],
      ["Molecular sieve desiccant", { needs: "boxed" }],
      ["AMS lite rotary spool holder", { needs: "lite" }],
      ["AMS lite feeder unit", { needs: "lite" }],
    ] as [string, Partial<Product>?][]
  ).map(([name, more]) => product("care", name, "", more)),
};

/** What's offered to the owner of this printer, with these AMS units set up: only what fits. */
export function productsFor(kind: PartKind, model: string, units: string[]): Product[] {
  const takes = modelOf(model)?.ams ?? [];
  const lite = units.includes("AMS lite");
  const boxed = units.some(u => u !== "AMS lite");
  const fits = (p: Product) =>
    (!p.models || p.models.includes(model as ModelId)) &&
    (p.needs !== "lite" || lite) &&
    // With none listed, nothing says there isn't a boxed one
    (p.needs !== "boxed" || boxed || !units.length) &&
    (kind !== "gear" || takes.includes(p.name));
  const found = (PRODUCTS[kind] ?? []).filter(fits);
  return kind === "gear" ? [...found, product("gear", `Bambu Lab ${model}`, "The printer")] : found;
}

// ── What's there already ──

const same = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();

/** The ones of this product already on the board. An order can describe one in more words. */
export const owned = (parts: Part[], p: Product, model: string = FIRST) =>
  parts.filter(
    x =>
      x.kind === p.kind &&
      (p.kind !== "nozzle" || (x.fits ?? FIRST) === hotendsOf(model)) &&
      (p.kind !== "tool" || (x.fits === model && !!x.for_thick === !!p.for_thick)) &&
      (p.kind !== "plate" || (x.bed ?? "") === plateBed(model)) &&
      same(x.name, p.name) &&
      x.size === p.size &&
      same(x.material, p.material) &&
      (p.name !== EFFECT_PLATE || same(x.finish, p.finish)),
  );

/** What to save. Described like the one that's there, if there is one, so the server counts them together. */
export function fieldsOf(
  parts: Part[],
  { about: _, models: __, needs: ___, ...p }: Product,
  state: Part["state"],
  model: string = FIRST,
) {
  if (p.kind === "tool") return { ...p, fits: model }; // each is its own item
  const there = owned(parts, { ...p, about: "" }, model);
  const like = there.find(x => x.state === state) ?? there[0];
  const bed = plateBed(model);
  const fields = p.kind === "nozzle" ? { ...p, fits: hotendsOf(model) } : p.kind === "plate" && bed ? { ...p, bed } : p;
  return like
    ? { ...fields, name: like.name, detail: like.detail, surface: like.surface, finish: like.finish }
    : fields;
}
