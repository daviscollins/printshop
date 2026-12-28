import { expect, test } from "vitest";
import { MODELS } from "../lib/models";
import { deskFor, explains } from "./minimal";

const toolsOf = (id: string) => MODELS.find(m => m.id === id)!.tools;

test("a printer with a rack of tools starts with the minimal desk, and no other does", () => {
  const minimal = MODELS.filter(m => deskFor(null, m.tools) === "minimal").map(m => m.id);
  expect(minimal).toEqual(["H3C", "P3C"]);
});

test("what was chosen on the device wins with any printer", () => {
  expect(deskFor("standard", toolsOf("H3C"))).toBe("standard");
  expect(deskFor("minimal", toolsOf("P2S"))).toBe("minimal");
});

test("only an owner who didn't choose is told why, and once", () => {
  expect(explains(null, toolsOf("P3C"), false, false)).toBe(true);
  expect(explains(null, toolsOf("P3C"), true, false)).toBe(false);
  expect(explains(null, toolsOf("P3C"), false, true)).toBe(false);
  expect(explains("minimal", toolsOf("P3C"), false, false)).toBe(false);
  expect(explains(null, toolsOf("P2S"), false, false)).toBe(false);
});
