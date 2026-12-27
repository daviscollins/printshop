import { expect, test } from "vitest";
import { isBetaAms, keptAms, MODELS } from "./models";

test("an AMS the picked printer can't take doesn't stay picked", () => {
  expect(keptAms("AMS lite", "A1")).toBe("AMS lite");
  expect(keptAms("AMS lite", "P2S")).toBe("");
  expect(keptAms("AMS 2 Pro", "")).toBe("AMS 2 Pro");
});

test("only a P2S with an AMS 2 Pro isn't beta", () => {
  expect(MODELS.filter(m => !m.beta).map(m => m.id)).toEqual(["P2S"]);
  expect(["AMS 2 Pro", "AMS", "AMS HT", "AMS lite"].filter(a => !isBetaAms(a))).toEqual(["AMS 2 Pro"]);
});
