// Which spools the Filament tab shows, and in what order.
import { rgb, saturation } from "../lib/color";
import type { Spool, SpoolState } from "../types";

export const STATES: Record<SpoolState, string> = {
  ordered: "On the way",
  sealed: "Sealed",
  open: "Open",
  finished: "Finished",
};
export const SORTS = { color: "Sort by color", left: "Least left first", dried: "Longest since dried" };
export type Sort = keyof typeof SORTS;

/** Why a spool that hasn't been opened has a full weight, or nothing for one whose weight can be set. */
export function whyFull(state: SpoolState) {
  if (state !== "sealed" && state !== "ordered") return "";
  const spool = state === "sealed" ? "A sealed spool" : "A spool on the way";
  return `${spool} is full. Change its status to Open to set what’s left.`;
}

export const spoolName = (s: Spool) => s.color || s.line || s.type || "Unnamed";
export const fullness = (s: Spool) => s.left / (s.total || 1000);
export const onHand = (s: Spool) => s.state !== "finished" && s.state !== "ordered";
export const typeOf = (s: Spool) => s.type || s.line.split(" ")[0];
export const newSpool = (): Partial<Spool> => ({
  brand: "Bambu Lab",
  line: "",
  type: "",
  color: "",
  hex: [],
  total: 1000,
  left: 1000,
  state: "sealed",
});

/** Spools of the same filament share this. */
const kindOf = (s: Spool) => `${s.brand}|${s.line}|${s.color || s.hex.join()}`.toLowerCase();

/**
 * How much there is of each filament. Low is judged per color, so a nearly empty spool with a full one behind it isn't low.
 */
export function stockOf(spools: Spool[], low: number) {
  const left = new Map<string, number>();
  const coming = new Map<string, number>();
  for (const s of spools) {
    const kind = kindOf(s);
    if (onHand(s)) left.set(kind, (left.get(kind) ?? 0) + s.left);
    if (s.state === "ordered") coming.set(kind, (coming.get(kind) ?? 0) + 1);
  }
  return {
    isLow: (s: Spool) => s.state !== "finished" && (left.get(kindOf(s)) ?? Infinity) < low,
    /** How many more like it are on the way. */
    coming: (s: Spool) => coming.get(kindOf(s)) ?? 0,
  };
}
export type Stock = ReturnType<typeof stockOf>;

/** Spools that aren't here have a filter to themselves. The others can be combined. */
const isAlone = (id: string) => id === "ordered" || id === "finished";
const isMaterial = (id: string) => id.startsWith("type:");

/** What's picked after a filter button is pressed. Nothing picked shows everything that's here. */
export function toggleFilter(picked: string[], id: string): string[] {
  if (id === "all") return [];
  if (picked.includes(id)) return picked.filter(p => p !== id);
  return isAlone(id) ? [id] : [...picked.filter(p => !isAlone(p)), id];
}

/** Any of the picked materials will do, but all of the rest has to be true. */
function passes(s: Spool, picked: string[], stock: Stock) {
  const alone = picked.find(isAlone);
  if (alone || !onHand(s)) return s.state === alone;
  const materials = picked.filter(isMaterial);
  if (materials.length && !materials.includes("type:" + typeOf(s))) return false;
  return !(picked.includes("low") && !stock.isLow(s)) && !(picked.includes("sealed") && s.state !== "sealed");
}

/** The filter buttons. A material's id is its name after "type:". Low and sealed count what's in the picked materials. */
export function filtersFor(spools: Spool[], stock: Stock, picked: string[] = []): { id: string; label: string }[] {
  const types = [...new Set(spools.filter(onHand).map(typeOf))].sort();
  const materials = picked.filter(isMaterial);
  const counted = (id: string, label: string) => {
    const count = (within: string[]) => spools.filter(s => passes(s, [...within, id], stock)).length;
    return count([]) ? [{ id, label: `${label} (${count(isAlone(id) ? [] : materials)})` }] : [];
  };
  return [
    { id: "all", label: "All" },
    ...(types.length > 1 ? types.map(t => ({ id: "type:" + t, label: t })) : []),
    ...counted("low", "Running low"),
    ...counted("sealed", "Sealed"),
    ...counted("ordered", "On the way"),
    ...counted("finished", "Finished"),
  ];
}

export function matches(s: Spool, picked: string[], words: string[], stock: Stock) {
  if (!passes(s, picked, stock)) return false;
  const text = [s.brand, s.line, s.type, s.color, s.place, s.note, s.loaded, s.state].join(" ").toLowerCase();
  return words.every(w => text.includes(w));
}

/** Where a color sits around the color wheel, from 0 to 6. Grays come after that, light to dark. */
export function hueOf(hex = "#888888") {
  const [r, g, b] = rgb(hex);
  const max = Math.max(r, g, b);
  const range = saturation(hex);
  if (range < 0.09 * 255) return 10 - (max / 255) * 3;
  const hue = max === r ? (g - b) / range + 6 : max === g ? (b - r) / range + 2 : (r - g) / range + 4;
  return hue % 6;
}

const ORDER: Record<Sort, (a: Spool, b: Spool) => number> = {
  color: (a, b) => hueOf(a.hex[0]) - hueOf(b.hex[0]) || spoolName(a).localeCompare(spoolName(b)) || a.left - b.left,
  left: (a, b) => a.left - b.left,
  dried: (a, b) => (a.dried || "0").localeCompare(b.dried || "0"),
};

/** One shelf for each material, in alphabetical order. */
export function shelvesOf(spools: Spool[], sort: Sort) {
  const shelves = new Map<string, Spool[]>();
  for (const s of spools) {
    const name = (s.brand && s.brand !== "Bambu Lab" ? s.brand + " " : "") + s.line;
    shelves.set(name, [...(shelves.get(name) ?? []), s]);
  }
  return [...shelves]
    .sort(([a], [b]) => (a < b ? -1 : 1))
    .map(([name, list]) => ({ name, spools: list.sort(ORDER[sort]), left: list.reduce((n, s) => n + s.left, 0) }));
}
