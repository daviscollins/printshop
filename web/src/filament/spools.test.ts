import { expect, test } from "vitest";
import type { Spool } from "../types";
import { hueOf, isRefill, shelvesOf, stockOf, whyFull } from "./spools";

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

test("only an unopened spool in no slot is called a refill", () => {
  expect(isRefill(spool({ state: "sealed", refill: true }))).toBe(true);
  expect(isRefill(spool({ state: "ordered", refill: true }))).toBe(true);
  expect(isRefill(spool({ state: "sealed" }))).toBe(false);
  expect(isRefill(spool({ state: "open", refill: true }))).toBe(false);
  expect(isRefill(spool({ state: "finished", refill: true }))).toBe(false);
  expect(isRefill(spool({ state: "sealed", refill: true, loaded: "A1" }))).toBe(false);
});
