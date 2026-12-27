// Bambu's own hardware for the P2S, so adding some is a matter of picking it.
// Names are the ones order_parts.py gives them, so what's added by hand and what's imported count as the same thing.
import type { Part, PartKind } from "../types";

export type Product = Pick<Part, "kind" | "name" | "size" | "material" | "surface" | "finish"> & {
  /** What it's for, in a few words. */
  about: string;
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

/** A P1S takes its own hotends: standard flow only, and no tungsten carbide. 0.4 mm in stainless comes in the box. */
const P1S_HOTENDS: Record<string, string[]> = {
  "0.2": ["Stainless steel"],
  "0.4": ["Stainless steel", "Hardened steel"],
  "0.6": ["Hardened steel"],
  "0.8": ["Hardened steel"],
};

const isSold = ({ size, material, flow }: HotendChoice, model: string) => {
  if (model === "P1S") return flow === "standard" && !!P1S_HOTENDS[size]?.includes(material);
  return size === "0.2" ? material === "Stainless steel" && flow === "standard" : material !== "Stainless steel";
};

export const materialsFor = (size: string, model = "P2S") =>
  Object.keys(HOTEND_MATERIALS).filter(material => isSold({ size, material, flow: "standard" }, model));
export const flowsFor = (size: string, model = "P2S") =>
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
export function withSize(choice: HotendChoice, size: string, model = "P2S"): HotendChoice {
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

export const PRODUCTS: Partial<Record<PartKind, Product[]>> = {
  plate: [
    product("plate", "Textured PEI plate", "The one it came with", { surface: "textured" }),
    product("plate", "Smooth PEI plate", "Glossy undersides", { surface: "smooth" }),
    product("plate", "Dual-texture PEI plate", "Smooth and textured sides", {
      surface: "textured",
      finish: "Dual-texture",
    }),
    product("plate", "Cool Plate SuperTack", "Extra grip for PLA", { surface: "smooth" }),
    product("plate", "Engineering plate", "Hotter materials", { surface: "smooth" }),
    product("plate", EFFECT_PLATE, "Patterned undersides", { surface: "holographic", finish: PATTERNS[0] }),
  ],
  gear: [
    product("gear", "AMS 2 Pro", "Four spools"),
    product("gear", "AMS HT", "One spool, dries hotter"),
    product("gear", "Bambu Lab P2S", "The printer"),
  ],
  care: [
    "Silicone sock",
    "Nozzle wiping pad",
    "Filament cutter",
    "Unclogging pin",
    "PTFE tube",
    "Lubricant oil",
    "Lubricant grease",
    "Glue stick",
    "Liquid glue",
    "Scraper",
    "Air filter",
    "Desiccant",
    "Silicone desiccant",
    "Molecular sieve desiccant",
  ].map(name => product("care", name)),
};

// ── What's there already ──

const same = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();

/** The ones of this product already on the board. An order can describe one in more words. */
export const owned = (parts: Part[], p: Product, model: string = "P2S") =>
  parts.filter(
    x =>
      x.kind === p.kind &&
      (p.kind !== "nozzle" || (x.fits ?? "P2S") === model) &&
      same(x.name, p.name) &&
      x.size === p.size &&
      same(x.material, p.material) &&
      (p.name !== EFFECT_PLATE || same(x.finish, p.finish)),
  );

/** What to save. Described like the one that's there, if there is one, so the server counts them together. */
export function fieldsOf(parts: Part[], { about: _, ...p }: Product, state: Part["state"], model: string = "P2S") {
  const there = owned(parts, { ...p, about: "" }, model);
  const like = there.find(x => x.state === state) ?? there[0];
  const fields = p.kind === "nozzle" ? { ...p, fits: model } : p;
  return like
    ? { ...fields, name: like.name, detail: like.detail, surface: like.surface, finish: like.finish }
    : fields;
}
