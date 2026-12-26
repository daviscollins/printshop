import { expect, test } from "vitest";
import type { PrintRun, Spool } from "../types";
import { costOf, money } from "./cost";

const run = (used: PrintRun["used"]) => ({ used }) as PrintRun;
const spools = [
  { id: "a", price: 20, total: 1000 },
  { id: "b", price: null, total: 1000 },
] as Spool[];
const on = { cost: true, kg_price: null };

test("a print costs what was used of each spool", () => {
  expect(costOf(run({ a: 50 }), spools, on)).toBeCloseTo(1);
  expect(costOf(run({ a: 50, b: 100 }), spools, { cost: true, kg_price: 10 })).toBeCloseTo(2);
});

test("there's no cost when it's off, or when a price or the amount isn't known", () => {
  expect(costOf(run({ a: 50 }), spools, { cost: false, kg_price: 10 })).toBeNull();
  expect(costOf(run({ a: 50, b: 100 }), spools, on)).toBeNull();
  expect(costOf(run(null), spools, on)).toBeNull();
});

test("money", () => {
  expect([money(0), money(0.004), money(1.234)]).toEqual(["$0.00", "under $0.01", "$1.23"]);
});
