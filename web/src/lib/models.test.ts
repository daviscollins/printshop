import { expect, test } from "vitest";
import { aModel, hotendsOf, isBetaAms, keptAms, MODELS, plateBed, printerNamed } from "./models";

test("an AMS the picked printer can't take doesn't stay picked", () => {
  expect(keptAms("AMS lite", "A1")).toBe("AMS lite");
  expect(keptAms("AMS lite", "P2S")).toBe("");
  expect(keptAms("AMS 2 Pro", "")).toBe("AMS 2 Pro");
});

test("only a P2S with an AMS 2 Pro isn't beta", () => {
  expect(MODELS.filter(m => !m.beta).map(m => m.id)).toEqual(["P2S"]);
  expect(["AMS 2 Pro", "AMS", "AMS HT", "AMS lite"].filter(a => !isBetaAms(a))).toEqual(["AMS 2 Pro"]);
});

test("a model's name is read out with the right article", () => {
  expect(["P2S", "A1 mini", "X2D", "H3C", "P3C"].map(aModel)).toEqual([
    "a P2S",
    "an A1 mini",
    "an X2D",
    "an H3C",
    "a P3C",
  ]);
});

test("a name is matched whole", () => {
  const names = ["Bambu Lab A1", "Bambu Lab A1 mini", "A1mini", "Bambu Lab P2S"];
  expect(names.map(printerNamed)).toEqual(["A1", "A1 mini", "A1 mini", "P2S"]);
});

test("a mini takes the A1's hotends and its own size of plate", () => {
  expect([hotendsOf("A1 mini"), plateBed("A1 mini"), plateBed("A1")]).toEqual(["A1", "180", ""]);
});

test("every printer that's offered says where its screen shows the hours", () => {
  const offered = MODELS.filter(m => m.offered);
  expect(offered.filter(m => !m.help?.hours.startsWith("Settings > Device"))).toEqual([]);
});
