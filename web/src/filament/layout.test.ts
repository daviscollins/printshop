import { expect, test } from "vitest";
import type { Spool } from "../types";
import { bestFit, inOrder, oneShelf, spotsIn, type Group, type Run } from "./layout";

const group = (name: string, count: number): Group => ({
  name,
  spools: Array<Spool>(count).fill({} as Spool),
  left: 0,
});
const shelves = (...counts: number[]) => counts.map((n, i) => group(String.fromCharCode(65 + i), n));
const shown = (rows: Run[][]) =>
  rows.map(row => row.map(r => `${r.group.name}${r.spools.length}@${r.at}${r.first ? "" : "+"}`).join(" "));

test("A to Z keeps the alphabet and leaves the gaps", () => {
  expect(shown(inOrder(shelves(2, 2, 1), 3))).toEqual(["A2@0", "B2@0 C1@2"]);
});

test("best fit brings a later shelf into a gap", () => {
  expect(shown(bestFit(shelves(2, 2, 1), 3))).toEqual(["A2@0 C1@2", "B2@0"]);
});

test("best fit leaves the alphabet alone when that costs nothing", () => {
  expect(shown(bestFit(shelves(1, 1, 1, 1, 1), 3))).toEqual(["A1@0 B1@1 C1@2", "D1@0 E1@1"]);
});

test("a shelf longer than a row goes on in the next, and others stand beside its end", () => {
  expect(shown(bestFit(shelves(4, 2), 3))).toEqual(["A3@0", "A1@0+ B2@1"]);
});

test("best fit never takes more rows, or skips or repeats a spool", () => {
  let seed = 1;
  const next = (most: number) => (seed = (seed * 48271) % 2147483647) % most;
  for (let i = 0; i < 500; i++) {
    const groups = shelves(...Array.from({ length: 1 + next(16) }, () => 1 + next(12)));
    const cols = 3 + next(7);
    const rows = bestFit(groups, cols);
    expect(rows.length).toBeLessThanOrEqual(inOrder(groups, cols).length);
    expect(rows.flat().reduce((n, r) => n + r.spools.length, 0)).toBe(groups.reduce((n, g) => n + g.spools.length, 0));
    for (const row of rows) expect(row.at(-1)!.at + row.at(-1)!.spools.length).toBeLessThanOrEqual(cols);
  }
});

test("the long shelf fills every row but the last", () => {
  expect(oneShelf(Array<Spool>(8).fill({} as Spool), 3).map(row => row.length)).toEqual([3, 3, 2]);
});

test("a narrow wall still has three spots", () => {
  expect([300, 680, 1192].map(spotsIn)).toEqual([3, 5, 9]);
});
