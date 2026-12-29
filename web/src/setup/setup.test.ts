import { expect, test } from "vitest";
import { connectPrinter, HINT, swapPrinter } from "../demo/setup";
import { asksAms, modelOf } from "../lib/models";
import type { Care, Cloud, Part, PrinterDesk } from "../types";
import { asksHours, foundSoFar } from "./asking";

const printer = { model: "P2S", ip: "192.168.1.20", serial: "22E8AJ000000000", code: "12345678" };

test("no model shows no model's details", () => {
  expect(modelOf("")).toBeUndefined();
  expect(modelOf("P2S")?.help).toBeDefined();
});

test("only a printer with an AMS of its own isn't asked which it has", () => {
  expect((["P2S", "P1S", "A1", "A1 mini", "X2D", "H3C", "P3C"] as const).filter(id => !asksAms(id))).toEqual([
    "H3C",
    "P3C",
  ]);
  expect(asksAms("")).toBe(true);
});

test("the demo plays out what its hint names, and anything else works", () => {
  expect(connectPrinter(printer).connected).toBe(true);
  expect(connectPrinter({ ...printer, code: "00000000" }).problem).toMatch("access code");
  expect(connectPrinter({ ...printer, ip: "192.168.1.99" }).problem).toMatch("No answer");
  expect(connectPrinter({ ...printer, serial: "01P00A000000000" }).mismatch).toBe("P1S");
  expect(connectPrinter({ ...printer, model: "P1S" }).mismatch).toBe("P2S");
  for (const value of ["00000000", "192.168.1.99", "01P00A000000000"]) expect(HINT).toMatch(value);
});

test("a model alone is saved without connecting", () => {
  expect(connectPrinter({ model: "P2S" })).toEqual({ saved: { model: "P2S" }, connected: false });
  expect(() => connectPrinter({ model: "X1C" })).toThrow();
});

test("the demo swaps the printer as the server does", () => {
  const parts: Part[] = [];
  swapPrinter(parts, "P2S");
  swapPrinter(parts, "P1S", "P2S");
  swapPrinter(parts, "P2S", "P1S");
  expect(parts.filter(p => p.on).map(p => p.name)).toEqual(["Bambu Lab P2S", "Textured PEI plate", "Hotend"]);
  expect(parts).toHaveLength(6);
});

test("the demo never keeps a model the serial number says is wrong", () => {
  expect(connectPrinter({ ...printer, serial: "01P00A000000000" })).toMatchObject({
    saved: { model: "P1S" },
    mismatch: "P1S",
  });
});

test("the demo gives stock parts only to a printer used for the first time", () => {
  const parts: Part[] = [];
  const used = new Set<"P2S" | "P1S">();
  swapPrinter(parts, "P1S", "", used);
  swapPrinter(parts, "P2S", "P1S", used);
  parts.splice(
    parts.findIndex(p => p.kind === "plate" && p.was_on === "P1S"),
    1,
  );
  swapPrinter(parts, "P1S", "P2S", used);
  expect(parts.filter(p => p.kind === "plate" && p.on)).toEqual([]);
});

const deskWith = (care: Partial<Care>) =>
  ({ id: "first", model: "P2S", care: { reading: null, ...care } }) as PrinterDesk;
const cloud = (reading: boolean) => ({ reading }) as Cloud;

test("only a printer that was added and has no hours yet is asked for them", () => {
  expect(asksHours("", deskWith({}))).toBe(true);
  expect(asksHours("P2S", deskWith({}))).toBe(false); // it was only changed
  expect(asksHours("", deskWith({ reading: { hours: 968, at: 1 } }))).toBe(false); // it was here before
  expect(asksHours("", undefined)).toBe(false);
});

test("the step says what was found, and never that nothing was while prints are still being read", () => {
  expect(foundSoFar(deskWith({ known: 144.4 }), cloud(false))).toBe("Optional. printshop already found 144 hours.");
  expect(foundSoFar(deskWith({ known: 0 }), cloud(true))).toBe("Optional. Your past prints are still coming in.");
  expect(foundSoFar(deskWith({ known: 12 }), cloud(true))).toBe("Optional. Your past prints are still coming in.");
  expect(foundSoFar(deskWith({ known: 0 }), cloud(false))).toBe("Optional. For the hour meter.");
});
