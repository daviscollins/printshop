import { modelOf } from "../lib/models";
import type { Part, PartKind, Surface, Printer } from "../types";

export const MATERIALS = ["Hardened steel", "Stainless steel", "Brass", "Tungsten carbide", "Diamond", "Ruby", "Other"];
export const SURFACES: Record<Exclude<Surface, "">, string> = {
  smooth: "Smooth",
  textured: "Textured",
  holographic: "Holographic",
};

/** Section headings on the pegboard, in the order they're shown. */
/** "gear" is only for wishes: what's here or on the way stands on the desk. */
export const SECTIONS: Partial<Record<PartKind, string>> = {
  plate: "Build plates",
  nozzle: "Hotends and nozzles",
  care: "Spares and care",
  other: "Everything else",
  gear: "Printers and AMS",
};
/** What one of each is called. */
export const KINDS: Record<PartKind, string> = {
  gear: "Printer or AMS",
  plate: "Build plate",
  nozzle: "Hotend or nozzle",
  care: "Spare or care",
  other: "Something else",
};

export const partName = (p: Pick<Part, "kind" | "size" | "name">) =>
  p.kind === "nozzle" && p.size ? `${p.size} mm ${p.name[0].toLowerCase()}${p.name.slice(1)}` : p.name;

/** What to call something that wasn't given a name. "" if it needs one, because its kind doesn't say enough. */
export function nameFor(p: Pick<Part, "kind" | "surface">): string {
  if (p.kind === "nozzle") return "Hotend";
  if (p.kind === "plate") return p.surface ? `${SURFACES[p.surface]} plate` : "Build plate";
  return "";
}

/** What it's made of, leaving out anything the name already says. */
export function madeOf(p: Part): string {
  if (p.kind === "nozzle") return p.material || "Material not set";
  if (p.kind !== "plate") return "";
  // Two sizes of a plate go by the same name
  const size = p.bed ? `${p.bed} mm` : "";
  if (!p.surface) return size;
  const name = p.name.toLowerCase();
  const finish = p.finish.toLowerCase();
  const root = p.surface.slice(0, 6);
  const surface = name.includes(root) || finish.includes(root) ? "" : SURFACES[p.surface];
  return [size, surface, finish && name.includes(finish) ? "" : p.finish].filter(Boolean).join(", ");
}

export const isPrinter = (p: Pick<Part, "kind" | "name">) => p.kind === "gear" && !/\bams\b/i.test(p.name);

/** What the printer says is fitted. Two nozzles are named, so one isn't taken for the other. */
export const onNow = (nozzles: NonNullable<Printer["nozzles"]>) =>
  nozzles.map(n => `${n.size} mm ${n.made ? n.made + " " : ""}nozzle${n.which ? ` (${n.which})` : ""}`).join(" and ");

/** How many of an entry are in the printer. A lone hotend entry fills both of two nozzles, if there are two of it. */
export function fittedCount(p: Part, all: Part[], model: string | undefined): number {
  const both = p.kind === "nozzle" && (modelOf(model)?.nozzles.length ?? 0) > 1 && p.qty > 1;
  return both && !all.some(x => x.kind === "nozzle" && x.on && x.id !== p.id) ? 2 : 1;
}

export function partState(p: Part, fitted = 1): string {
  if (p.state === "ordered") return "On the way";
  if (p.state === "wishlist") return "On the wishlist";
  if (!p.qty) return "None left";
  if (p.kind === "gear") return p.on ? "" : "In storage";
  if (p.on && p.qty === fitted) return fitted === 2 ? "Two on the printer" : "On the printer";
  return p.low != null && p.qty <= p.low ? "Running low" : "";
}

/** Not on the board: wished for, on the way, used up, or the only one is in the printer. */
export const isOut = (p: Part, fitted = 1) => p.state !== "here" || !p.qty || (p.on && p.qty === fitted);

const ORDER: Part["state"][] = ["here", "ordered", "wishlist"];

export function pegboard(parts: Part[]) {
  return (Object.keys(SECTIONS) as PartKind[])
    .map(kind => ({
      kind,
      title: SECTIONS[kind]!,
      parts: parts
        .filter(p => p.kind === kind && (kind !== "gear" || p.state === "wishlist"))
        .sort(
          (x, y) =>
            ORDER.indexOf(x.state) - ORDER.indexOf(y.state) ||
            x.name.localeCompare(y.name, undefined, { numeric: true }) ||
            (+x.size || 0) - (+y.size || 0),
        ),
    }))
    .filter(s => s.parts.length);
}
