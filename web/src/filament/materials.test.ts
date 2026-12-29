import { expect, test, it } from "vitest";
import type { CatalogColor, Spool } from "../types";
import { familiesOf, otherBrands, typeFromLine, brandChoices, materialChoices, COMMON } from "./materials";

const colors = (...lines: string[]) =>
  lines.map(line => ({ line, name: "", sku: "", hex: [] }) as unknown as CatalogColor);
const from = (...brands: string[]) => brands.map(brand => ({ brand }) as Spool);

test("a material's type comes from its name", () => {
  expect(typeFromLine("PLA Basic")).toBe("PLA");
  expect(typeFromLine("PETG-CF")).toBe("PETG");
  expect(typeFromLine("PLA+")).toBe("PLA");
  expect(typeFromLine("Support for PLA")).toBe("Support");
});

test("every material is in one group, with the plain one first", () => {
  const lines = ["PLA Aero", "PLA Basic", "PA6-CF", "ASA", "ABS-GF", "PLA Aero", "PVA", "TPU 95A"];
  expect(familiesOf(colors(...lines))).toEqual([
    { name: "PLA", lines: ["PLA Basic", "PLA Aero"] },
    { name: "ABS, ASA", lines: ["ABS-GF", "ASA"] },
    { name: "TPU", lines: ["TPU 95A"] },
    { name: "Support", lines: ["PVA"] },
    { name: "Engineering", lines: ["PA6-CF"] },
  ]);
});

test("brands on the shelf come first, once each and without Bambu", () => {
  const brands = otherBrands(from("Bambu Lab", "Fiberlogy", "esun", "", "Fiberlogy"));
  expect(brands.slice(0, 3)).toEqual(["Fiberlogy", "esun", "Polymaker"]);
  expect(brands).toHaveLength(8);
});

it("lists Bambu Lab first, then the shelf's brands, then well-known ones, once each", () => {
  const brands = brandChoices([{ brand: "Acme" }, { brand: "esun" }, { brand: "Bambu Lab" }] as never);
  expect(brands.slice(0, 3)).toEqual(["Bambu Lab", "Acme", "esun"]);
  expect(brands.filter(b => b.toLowerCase() === "esun")).toHaveLength(1);
});

it("gives Bambu its own materials and other brands the common ones", () => {
  const catalog = [{ line: "PLA Galaxy" }] as never;
  expect(materialChoices("Bambu Lab", catalog)).toEqual([{ name: "PLA", lines: ["PLA Galaxy"] }]);
  expect(materialChoices("eSUN", catalog)).toBe(COMMON);
});
