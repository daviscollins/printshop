// Which board an accessory is on: that of every printer it fits. What isn't known is on all of them. The server's
// fits_model() goes only by what's saved, for the spares a job counts.
import { FIRST, hotendsOf, MODELS, plateBed, printerNamed } from "../lib/models";
import type { ModelId, Part } from "../types";
import { PRODUCTS, type Product } from "./bambu";
import { isPrinter } from "./parts";
import { amsKind } from "./setup";

type Fitted = Pick<Part, "kind" | "name"> & Partial<Pick<Part, "for_models" | "fits" | "bed">>;

const only = (fits: (model: ModelId) => boolean) => MODELS.map(m => m.id).filter(fits);
const takes = (ams: string) => only(id => !!MODELS.find(m => m.id === id)!.ams.includes(ams));
const same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();

/** What Bambu sells it for, or null for all. */
const soldFor = ({ models, needs }: Product) => models ?? (needs === "lite" ? takes("AMS lite") : null);

/** The models it fits, or null if that isn't known or it's all of them. */
export function modelsFor(part: Fitted): ModelId[] | null {
  return part.for_models?.length ? part.for_models : workedOut(part);
}

/** The same without what the owner said. */
export function workedOut(part: Fitted): ModelId[] | null {
  const { kind, name, fits } = part;
  if (kind === "nozzle") return only(id => hotendsOf(id) === (fits ?? FIRST));
  if (kind === "tool") return fits ? [fits] : null;
  if (kind === "gear") {
    if (isPrinter(part)) return printerNamed(name) ? [printerNamed(name)!] : null;
    return amsKind(name) ? takes(amsKind(name)) : null;
  }
  const product = PRODUCTS[kind]?.find(p => same(p.name, name));
  const sold = product ? soldFor(product) : null;
  if (kind === "plate") {
    const sized = only(id => plateBed(id) === (part.bed ?? ""));
    const both = sized.filter(id => !sold || sold.includes(id));
    return both.length ? both : sized;
  }
  return fits ? [fits] : sold;
}

/** Whether it fits none of the printers that are set up, so it's on every board and says what it's for. */
export function fitsNone(part: Fitted, printers: string[]): boolean {
  const models = modelsFor(part);
  return !!models && !models.some(id => printers.includes(id));
}

/** Whether it's on the board of a printer: `model` is its, and `printers` are the models of all. */
export const isOnBoard = (part: Fitted & Pick<Part, "on">, model: string, printers: string[]) =>
  part.on || !model || (modelsFor(part)?.includes(model as ModelId) ?? true) || fitsNone(part, printers);

/** "For A1 and A1 mini", or "" if it fits one of the owner's. */
export function forText(part: Fitted, printers: string[]): string {
  const models = modelsFor(part);
  if (!models || !printers.length || !fitsNone(part, printers)) return "";
  if (models.length > 3) return "For other printers";
  return `For ${[models.slice(0, -1).join(", "), models.at(-1)].filter(Boolean).join(" and ")}`;
}
