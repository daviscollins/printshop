import { expect, test } from "vitest";
import type { Spool } from "../types";
import { filtersFor, hueOf, matches, shelvesOf, stockOf, toggleFilter, whyFull } from "./spools";

const spool = (s: Partial<Spool>) =>
  ({
    brand: "Bambu Lab",
    line: "PLA Basic",
    color: "Black",
    hex: ["#000000"],
    left: 1000,
    state: "open",
    ...s,
  }) as Spool;

test("a nearly empty spool isn't low when there's a full one of the same color", () => {
  const nearlyEmpty = spool({ left: 50 });
  expect(stockOf([nearlyEmpty], 200).isLow(nearlyEmpty)).toBe(true);
  expect(stockOf([nearlyEmpty, spool({})], 200).isLow(nearlyEmpty)).toBe(false);
  expect(stockOf([nearlyEmpty, spool({ color: "Red" })], 200).isLow(nearlyEmpty)).toBe(true);
});

test("spools on the way don't count as stock", () => {
  const nearlyEmpty = spool({ left: 50 });
  const stock = stockOf([nearlyEmpty, spool({ state: "ordered" })], 200);
  expect(stock.isLow(nearlyEmpty)).toBe(true);
  expect(stock.coming(nearlyEmpty)).toBe(1);
});

test("spools that aren't here only show under their own filter", () => {
  const finished = spool({ state: "finished" });
  const stock = stockOf([finished], 200);
  expect([[], ["type:PLA"], ["finished"]].filter(f => matches(finished, f, [], stock))).toEqual([["finished"]]);
});

test("a search matches every word, in any field", () => {
  const s = spool({ place: "Dry box" });
  const stock = stockOf([s], 200);
  expect(matches(s, [], ["dry", "black"], stock)).toBe(true);
  expect(matches(s, [], ["dry", "red"], stock)).toBe(false);
});

test("filters combine: any of the materials, and everything else", () => {
  const spools = ["PLA", "PETG", "ABS"].flatMap(line => [spool({ line }), spool({ line, state: "sealed" })]);
  const stock = stockOf(spools, 200);
  const found = (picked: string[]) =>
    spools.filter(s => matches(s, picked, [], stock)).map(s => `${s.line} ${s.state}`);
  expect(found(["type:PLA", "sealed"])).toEqual(["PLA sealed"]);
  expect(found(["type:PLA", "type:PETG", "sealed"])).toEqual(["PLA sealed", "PETG sealed"]);
  expect(filtersFor(spools, stock, ["type:PLA"]).at(-1)?.label).toBe("Sealed (1)");
});

test("filters are toggles, and On the way is left alone by the others", () => {
  expect(toggleFilter(["type:PLA"], "sealed")).toEqual(["type:PLA", "sealed"]);
  expect(toggleFilter(["type:PLA", "sealed"], "type:PLA")).toEqual(["sealed"]);
  expect(toggleFilter(["type:PLA", "sealed"], "all")).toEqual([]);
  expect(toggleFilter(["type:PLA"], "ordered")).toEqual(["type:PLA", "ordered"]);
  expect(toggleFilter(["type:PLA", "ordered"], "ordered")).toEqual(["type:PLA"]);
  expect(toggleFilter(["ordered"], "type:PLA")).toEqual(["type:PLA", "ordered"]);
  expect(toggleFilter(["type:PLA", "ordered"], "all")).toEqual(["ordered"]);
  expect(toggleFilter(["type:PLA", "ordered"], "finished")).toEqual(["finished", "ordered"]);
  expect(toggleFilter(["finished", "ordered"], "sealed")).toEqual(["sealed", "ordered"]);
});

test("open and sealed are either, and running low narrows them", () => {
  const spools = [spool({ left: 50 }), spool({ color: "Red" }), spool({ color: "Blue", state: "sealed" })];
  const stock = stockOf(spools, 200);
  const found = (picked: string[]) => spools.filter(s => matches(s, picked, [], stock)).map(s => s.color);
  expect(found(["open"])).toEqual(["Black", "Red"]);
  expect(found(["open", "sealed"])).toEqual(["Black", "Red", "Blue"]);
  expect(found(["open", "low"])).toEqual(["Black"]);
  expect(filtersFor(spools, stock).map(f => f.label)).toContain("Open (2)");
});

test("spools on the way join whatever is shown, going only by material", () => {
  const spools = [
    spool({ color: "Red" }),
    spool({ color: "Red", state: "ordered" }),
    spool({ line: "ABS", state: "ordered" }),
    spool({ color: "Blue", state: "finished" }),
  ];
  const stock = stockOf(spools, 200);
  const found = (picked: string[]) =>
    spools.filter(s => matches(s, picked, [], stock)).map(s => `${s.line} ${s.state}`);
  expect(found([])).toEqual(["PLA Basic open"]);
  expect(found(["ordered"])).toEqual(["PLA Basic open", "PLA Basic ordered", "ABS ordered"]);
  expect(found(["sealed", "ordered"])).toEqual(["PLA Basic ordered", "ABS ordered"]);
  expect(found(["finished", "ordered"])).toEqual(["PLA Basic ordered", "ABS ordered", "PLA Basic finished"]);
  expect(found(["type:PLA", "ordered"])).toEqual(["PLA Basic open", "PLA Basic ordered"]);

  expect(filtersFor(spools, stock).map(f => f.id)).toEqual(["all", "open", "ordered", "finished"]);
  expect(filtersFor(spools, stock, ["ordered"]).map(f => f.id)).toContain("type:ABS");
  expect(filtersFor(spools, stock, ["type:PLA"]).find(f => f.id === "ordered")?.label).toBe("On the way (1)");
});

test("filters only show when they'd find something", () => {
  const spools = [spool({}), spool({ line: "PETG Basic", state: "sealed" })];
  expect(filtersFor(spools, stockOf(spools, 200)).map(f => f.label)).toEqual([
    "All",
    "PETG",
    "PLA",
    "Open (1)",
    "Sealed (1)",
  ]);
});

test("colors are shelved around the color wheel, then grays from light to dark", () => {
  const colors = ["#000000", "#0000FF", "#FFFFFF", "#00FF00", "#FF0000"];
  expect(colors.sort((a, b) => hueOf(a) - hueOf(b))).toEqual(["#FF0000", "#00FF00", "#0000FF", "#FFFFFF", "#000000"]);
});

test("each material gets a shelf", () => {
  const shelves = shelvesOf(
    [spool({ left: 300 }), spool({ left: 100 }), spool({ brand: "Other", line: "ABS" })],
    "left",
  );
  expect(shelves.map(s => [s.name, s.left])).toEqual([
    ["Other ABS", 1000],
    ["PLA Basic", 400],
  ]);
  expect(shelves[1].spools.map(s => s.left)).toEqual([100, 300]);
});

test("only a spool that hasn't been opened is locked to a full weight", () => {
  expect((["sealed", "ordered", "open", "finished"] as const).map(state => !!whyFull(state))).toEqual([
    true,
    true,
    false,
    false,
  ]);
});
