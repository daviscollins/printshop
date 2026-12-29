import { modelOf } from "../lib/models";
import { toolSize } from "../printer/tools";
import type { Part, PartKind, Surface, Printer, Tool } from "../types";

export const MATERIALS = ["Hardened steel", "Stainless steel", "Brass", "Tungsten carbide", "Diamond", "Ruby", "Other"];
export const SURFACES: Record<Exclude<Surface, "">, string> = {
  smooth: "Smooth",
  textured: "Textured",
  holographic: "Holographic",
};

/** Section headings on the pegboard, in the order they're shown. */
/** "gear" is only for wishes: what's here or on the way stands on the desk. Tools have a rack of their own. */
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
  tool: "Tool",
  care: "Spare or care",
  other: "Something else",
};

export const partName = (p: Pick<Part, "kind" | "size" | "name">) =>
  (p.kind === "nozzle" || p.kind === "tool") && p.size && p.name
    ? `${p.size} mm ${p.kind === "tool" ? p.name : p.name[0].toLowerCase() + p.name.slice(1)}`
    : p.name;

/** What to call something that wasn't given a name. "" if it needs one, because its kind doesn't say enough. */
export function nameFor(p: Pick<Part, "kind" | "surface">): string {
  if (p.kind === "nozzle") return "Hotend";
  if (p.kind === "tool") return "PrintTool";
  if (p.kind === "plate") return p.surface ? `${SURFACES[p.surface]} plate` : "Build plate";
  return "";
}

/** What it's made of, leaving out anything the name already says. */
export function madeOf(p: Part): string {
  if (p.kind === "nozzle") return p.material || "Material not set";
  if (p.kind === "tool") return p.material;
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
  if (p.used) return p.used;
  const both = p.kind === "nozzle" && (modelOf(model)?.nozzles.length ?? 0) > 1 && p.qty > 1;
  return both && !all.some(x => x.kind === "nozzle" && x.on && x.id !== p.id) ? 2 : 1;
}

/** How many no printer uses. `fitted` is how many this one does. */
export const spareOf = (p: Part, fitted = p.used ?? 1) =>
  Math.max(0, p.qty - (p.on ? fitted : 0) - (p.others ?? []).reduce((sum, o) => sum + o.count, 0));

/** Where else it's in use: "On the A1 mini", or "One on the A1 mini" when there are more of it. */
export const elsewhere = (p: Part): string[] =>
  (p.others ?? []).map(({ name, count }) =>
    p.qty === count ? `On the ${name}` : `${["", "One", "Two"][count] ?? count} on the ${name}`,
  );

export function partState(p: Part, fitted = 1): string {
  if (p.state === "ordered") return "On the way";
  if (p.state === "wishlist") return "On the wishlist";
  if (!p.qty) return "None left";
  if (p.kind === "gear") return p.on || !spareOf(p) ? "" : "In storage";
  if (p.on && p.qty === fitted) return fitted === 2 ? "Two on the printer" : "On the printer";
  return p.low != null && p.qty <= p.low ? "Running low" : "";
}

/** Not on the board: wished for, on the way, used up, or every one is in a printer. */
export const isOut = (p: Part, fitted = 1) => p.state !== "here" || !p.qty || !spareOf(p, fitted);

/** "14 h printed", or nothing for a tool the printer gave no hours for. */
export const hoursOf = ({ hours }: Part) => (hours == null ? "" : `${Math.round(hours)} h printed`);

const byState = (x: Part, y: Part) =>
  ORDER.indexOf(x.state) - ORDER.indexOf(y.state) ||
  x.name.localeCompare(y.name, undefined, { numeric: true }) ||
  (+x.size || 0) - (+y.size || 0);

/** Every slot a tool can go in, with the one that's there. */
export const slotsOf = (parts: Part[], model: string | undefined) =>
  Array.from({ length: modelOf(model)?.tools ?? 0 }, (_, i) => ({
    n: i + 1,
    part: parts.find(p => p.kind === "tool" && p.on && p.position === i + 1),
  }));

/** Every position of the rack with the tool that's in it, then the tools that aren't. Nothing on other printers. */
export function rackOf(parts: Part[], model: string | undefined, reported: Tool[] = []) {
  const tools = parts.filter(p => p.kind === "tool");
  const count = modelOf(model)?.tools ?? 0;
  const inRack = (p: Part) => p.on && !!p.position && p.position <= count;
  return {
    positions: Array.from({ length: tools.some(inRack) || reported.length ? count : 0 }, (_, i) => {
      const said = reported.find(t => t.n === i + 1);
      return {
        n: i + 1,
        part: tools.find(p => inRack(p) && p.position === i + 1),
        says: said ? toolSize(said) : "Empty",
      };
    }),
    others: tools.filter(p => !inRack(p)).sort(byState),
  };
}

const ORDER: Part["state"][] = ["here", "ordered", "wishlist"];

export function pegboard(parts: Part[]) {
  return (Object.keys(SECTIONS) as PartKind[])
    .map(kind => ({
      kind,
      title: SECTIONS[kind]!,
      parts: parts.filter(p => p.kind === kind && (kind !== "gear" || p.state === "wishlist")).sort(byState),
    }))
    .filter(s => s.parts.length);
}
