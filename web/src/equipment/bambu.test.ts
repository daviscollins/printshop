import { expect, test } from "vitest";
import type { Part } from "../types";
import {
  EFFECT_PLATE,
  fieldsOf,
  flowsFor,
  hotend,
  materialsFor,
  soldFor,
  owned,
  PRODUCTS,
  productsFor,
  withSize,
} from "./bambu";
import { nameFor } from "./parts";

const plate = (name: string) => PRODUCTS.plate!.find(p => p.name === name)!;
const part = (p: Partial<Part>) => ({ id: "x", detail: "", qty: 1, state: "here", ...p }) as Part;

test("only hotends Bambu sells can be put together", () => {
  expect([materialsFor("0.2"), flowsFor("0.2")]).toEqual([["Stainless steel"], ["standard"]]);
  expect([materialsFor("0.6"), flowsFor("0.6")]).toEqual([
    ["Hardened steel", "Tungsten carbide"],
    ["standard", "high"],
  ]);
});

test("changing the size keeps the rest when it can", () => {
  const choice = { size: "0.4", material: "Tungsten carbide", flow: "high" } as const;
  expect(withSize(choice, "0.8")).toEqual({ ...choice, size: "0.8" });
  const fine = withSize(choice, "0.2");
  expect(fine).toEqual({ size: "0.2", material: "Stainless steel", flow: "standard" });
  expect(withSize(fine, "0.4").material).toBe("Hardened steel");
});

test("a product counts with the one from an order, however the order describes it", () => {
  const ordered = part({ ...plate("Dual-texture PEI plate"), finish: "Smooth / Textured PEI", state: "ordered" });
  expect(fieldsOf([ordered], plate("Dual-texture PEI plate"), "here").finish).toBe("Smooth / Textured PEI");
  expect(fieldsOf([], plate("Dual-texture PEI plate"), "here").finish).toBe("Dual-texture");
});

test("other patterns, sizes and materials are other products", () => {
  const effect = plate(EFFECT_PLATE);
  expect(owned([part(effect)], { ...effect, finish: "Galaxy" })).toEqual([]);
  const standard = hotend({ size: "0.4", material: "Hardened steel", flow: "standard" });
  expect(owned([part(standard)], standard)).toHaveLength(1);
  expect(owned([part(standard)], { ...standard, material: "Tungsten carbide" })).toEqual([]);
  expect(owned([part(standard)], hotend({ size: "0.4", material: "Hardened steel", flow: "high" }))).toEqual([]);
});

test("a hotend or plate doesn't need a name", () => {
  expect(nameFor({ kind: "nozzle", surface: "" })).toBe("Hotend");
  expect(nameFor({ kind: "plate", surface: "smooth" })).toBe("Smooth plate");
  expect(nameFor({ kind: "other", surface: "" })).toBe("");
});

test("a hotend for another printer isn't one that's owned", () => {
  const standard = hotend({ size: "0.4", material: "Hardened steel", flow: "standard" });
  const mine = part(standard);
  expect(owned([mine], standard, "P2S")).toHaveLength(1);
  expect(owned([mine], standard, "P1S")).toEqual([]);
  expect(owned([{ ...mine, fits: "P1S" }], standard, "P1S")).toHaveLength(1);
  expect(fieldsOf([mine], standard, "here", "P1S")).toMatchObject({ fits: "P1S" });
});

test("a P1S is offered only its own hotends", () => {
  expect(["0.2", "0.4", "0.6", "0.8"].map(size => materialsFor(size, "P1S"))).toEqual([
    ["Stainless steel"],
    ["Stainless steel", "Hardened steel"],
    ["Hardened steel"],
    ["Hardened steel"],
  ]);
  expect(soldFor("P1S")).toEqual({ materials: ["Stainless steel", "Hardened steel"], flows: ["standard"] });
  expect(flowsFor("0.4", "P1S")).toEqual(["standard"]);
  const choice = { size: "0.4", material: "Stainless steel", flow: "standard" } as const;
  expect(withSize(choice, "0.6", "P1S").material).toBe("Hardened steel");
});

const names = (kind: Parameters<typeof productsFor>[0], model: string, ...units: string[]) =>
  productsFor(kind, model, units).map(p => p.name);

test("only what fits the printer and its AMS is offered", () => {
  expect(names("gear", "P2S")).toEqual(["AMS 2 Pro", "AMS", "AMS HT", "Bambu Lab P2S"]);
  expect(names("gear", "P1S").at(-1)).toBe("Bambu Lab P1S");
  expect(names("gear", "A1")).toEqual(["AMS lite", "AMS 2 Pro", "AMS", "AMS HT", "Bambu Lab A1"]);
  expect(names("plate", "P2S")).toContain("Engineering plate");
  expect(names("plate", "A1")).toContain("Engineering plate");
  const lite = names("care", "A1", "AMS lite");
  expect(lite).toEqual(expect.arrayContaining(["Purge wiper", "AMS lite feeder unit", "Silicone sock"]));
  expect(lite).toContain("Nozzle wiping pad"); // the A1 has one as well as its purge wiper
  expect(lite).toEqual(expect.arrayContaining(["Nozzle cleaning sponge", "Cleaning wipes"]));
  expect(names("care", "P2S")).not.toContain("Cleaning wipes");
  for (const other of ["Air filter", "Desiccant"]) expect(lite).not.toContain(other);
  expect(names("care", "P2S", "AMS 2 Pro")).toContain("Desiccant");
  expect(names("care", "P2S", "AMS 2 Pro")).not.toContain("Purge wiper");
  expect(names("care", "A1")).toContain("Desiccant"); // none listed, so nothing is ruled out
});

test("an X2D is offered its wiper, flow blocker, plates and air filter", () => {
  expect(names("care", "X2D", "AMS 2 Pro")).toEqual(
    expect.arrayContaining(["Purge wiper", "Flow blocker", "Air filter", "Desiccant"]),
  );
  expect(names("care", "P2S")).not.toContain("Flow blocker");
  expect(names("plate", "X2D")).toEqual(expect.arrayContaining(["Cool Plate SuperTack", "Engineering plate"]));
  expect(names("gear", "X2D")).not.toContain("AMS lite");
});

test("a mini isn't offered a SuperTack or Engineering plate", () => {
  const plates = names("plate", "A1 mini");
  expect(plates).toContain("Textured PEI plate");
  expect(plates.filter(n => /SuperTack|Engineering/.test(n))).toEqual([]);
  expect(names("care", "A1 mini", "AMS lite")).toContain("Purge wiper");
  expect(names("gear", "A1 mini").at(-1)).toBe("Bambu Lab A1 mini");
});

test("an H3C and a P3C are offered tools, their plates and spares, and never their own AMS", () => {
  expect(names("tool", "H3C")).toEqual(["PrintTool", "PrintTool"]);
  expect(names("tool", "P2S")).toEqual([]);
  expect(names("plate", "H3C")).toEqual(["Textured PEI plate", "Cool Plate SuperTack", "Engineering plate"]);
  expect(names("plate", "P3C")).toEqual(expect.arrayContaining(["Dual-texture PEI plate", EFFECT_PLATE]));
  for (const model of ["H3C", "P3C"]) {
    expect(names("gear", model)).toEqual(["AMS 2 Pro", "AMS", "AMS HT", `Bambu Lab ${model}`]);
    expect(names("care", model)).toEqual(expect.arrayContaining(["Grease for Toolhead", "FEP tube", "Air filter"]));
  }
  expect(names("care", "P2S")).not.toContain("Grease for Toolhead");
});

test("a tool counts only with ones for the same printer and filament", () => {
  const [thin, thick] = productsFor("tool", "P3C", []);
  const mine = part({ ...thin, fits: "P3C" });
  expect(owned([mine], thin, "P3C")).toHaveLength(1);
  expect(owned([mine], thick, "P3C")).toEqual([]);
  expect(owned([mine], thin, "H3C")).toEqual([]);
  expect(fieldsOf([mine], thick, "here", "P3C")).toMatchObject({ kind: "tool", fits: "P3C", for_thick: true });
});
