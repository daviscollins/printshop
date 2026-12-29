import { expect, test } from "vitest";
import { MODELS, plateBed } from "../lib/models";
import type { ModelId, Part, PartKind } from "../types";
import { fieldsOf, hotend, PRODUCTS, productsFor, type Product } from "./bambu";
import { fitsNone, forText, isOnBoard, modelsFor } from "./fits";

const IDS = MODELS.map(m => m.id);
const part = (p: object) => ({ id: "x", kind: "care", name: "", detail: "", qty: 1, on: false, ...p }) as Part;
const isSold = (p: Product, model: ModelId) =>
  // With no AMS listed, and with a lite: between them that's everything for the model
  [[], ["AMS lite"]].some(units =>
    productsFor(p.kind, model, units).some(x => x.name === p.name && x.for_thick === p.for_thick),
  ) &&
  (p.needs !== "lite" || MODELS.find(m => m.id === model)!.ams.includes("AMS lite"));

test("with any two printers, each of Bambu's products is on the boards it's sold for and no others", () => {
  for (const [kind, products] of Object.entries(PRODUCTS) as [PartKind, Product[]][])
    for (const product of products)
      for (const bought of IDS.filter(id => isSold(product, id))) {
        const saved = part({ ...fieldsOf([], product, "here", bought), on: false });
        // A plate also has to be the size of the bed, and a tool is for one model
        const fits = (id: ModelId) =>
          isSold(product, id) &&
          (kind !== "plate" || plateBed(id) === plateBed(bought)) &&
          (kind !== "tool" || id === bought);
        for (const other of IDS)
          for (const desk of [bought, other])
            expect(isOnBoard(saved, desk, [bought, other]), `${product.name} for ${bought} at ${desk}`).toBe(
              fits(desk),
            );
      }
});

test("a hotend is on the boards of the printers that share it", () => {
  const saved = part(
    fieldsOf([], hotend({ size: "0.4", material: "Hardened steel", flow: "standard" }), "here", "X2D"),
  );
  expect(modelsFor(saved)).toEqual(["P2S", "X2D"]);
  expect(modelsFor({ ...saved, fits: "A1" })).toEqual(["A1", "A1 mini"]);
  expect(modelsFor(part({ kind: "nozzle", name: "Hotend" }))).toEqual(["P2S", "X2D"]); // from before there were models
});

test("one that isn't known is on every board", () => {
  const glue = part({ name: "Homemade glue" });
  for (const id of IDS) expect(isOnBoard(glue, id, IDS)).toBe(true);
  expect(forText(glue, ["P2S"])).toBe("");
});

test("what the owner says wins", () => {
  const sock = part({ name: "Purge wiper", fits: "A1", for_models: ["P2S"] });
  expect([isOnBoard(sock, "P2S", ["P2S", "A1"]), isOnBoard(sock, "A1", ["P2S", "A1"])]).toEqual([true, false]);
});

test("one that fits none is on every board and says what it's for", () => {
  const wiper = part({ name: "Nozzle cleaning sponge" });
  expect(["P2S", "P1S"].map(id => isOnBoard(wiper, id, ["P2S", "P1S"]))).toEqual([true, true]);
  expect(forText(wiper, ["P2S", "P1S"])).toBe("For A1 and A1 mini");
  expect(forText(wiper, ["P2S", "A1"])).toBe("");
  expect(fitsNone(part({ kind: "gear", name: "AMS lite" }), ["P2S"])).toBe(true);
  expect(forText(part({ name: "Air filter" }), ["A1"])).toBe("For other printers");
});

test("one in use is always at its desk", () => {
  expect(isOnBoard(part({ name: "Purge wiper", fits: "A1", on: true }), "P2S", ["P2S", "A1"])).toBe(true);
});
