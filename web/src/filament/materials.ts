// The materials offered when a spool is added.
import type { CatalogColor, Spool } from "../types";

/** What a material is made of, going by its name: "PLA Basic" is PLA. */
export function typeFromLine(line: string) {
  const known = line.match(/^(PLA|PETG|PET|ABS|ASA|TPU|PC|PVA|PA6|PA|PAHT|PPA|PPS|Support)\b/i);
  return known ? known[0] : line.split(" ")[0];
}

const FAMILIES: [name: string, types: string[]][] = [
  ["PLA", ["PLA"]],
  ["PETG", ["PETG"]],
  ["ABS, ASA", ["ABS", "ASA"]],
  ["TPU", ["TPU"]],
  ["Support", ["Support", "PVA"]],
];
const REST = "Engineering";

/** Bambu's materials in groups, with the plain one first in each. */
export function familiesOf(catalog: CatalogColor[]): { name: string; lines: string[] }[] {
  const plainFirst = (a: string, b: string) =>
    Number(b.endsWith(" Basic")) - Number(a.endsWith(" Basic")) || a.localeCompare(b);
  const lines = [...new Set(catalog.map(c => c.line))].sort(plainFirst);
  const familyOf = (line: string) =>
    FAMILIES.find(([, types]) => types.includes(typeFromLine(line).split("-")[0]))?.[0] ?? REST;
  return [...FAMILIES.map(([name]) => name), REST]
    .map(name => ({ name, lines: lines.filter(line => familyOf(line) === name) }))
    .filter(f => f.lines.length);
}

/** Materials most brands sell, to start from. */
export const COMMON = ["PLA", "PLA+", "PLA Matte", "PLA Silk", "PETG", "ABS", "ASA", "TPU"];

const BRANDS = ["Polymaker", "eSUN", "Sunlu", "Overture", "Elegoo", "Hatchbox", "Prusament", "Creality"];
export const isBambu = (brand: string) => /^bambu/i.test(brand.trim());

/** Other brands to pick from: the ones on the shelf first, then well-known ones. */
export function otherBrands(spools: Spool[], most = 8) {
  const used = spools.map(s => s.brand.trim()).filter(b => b && !isBambu(b));
  const names = new Map<string, string>();
  for (const b of [...used, ...BRANDS]) if (!names.has(b.toLowerCase())) names.set(b.toLowerCase(), b);
  return [...names.values()].slice(0, most);
}

/** Every brand to choose from on a card. */
export const brandChoices = (spools: Spool[]) => ["Bambu Lab", ...otherBrands(spools, Infinity)];

/** The materials to choose from: Bambu's own, in groups, or the ones most brands sell. */
export const materialChoices = (brand: string, catalog: CatalogColor[]) =>
  isBambu(brand) && catalog.length ? familiesOf(catalog) : COMMON;
