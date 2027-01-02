import { expect, test } from "vitest";
import type { Spool, SpoolState } from "../types";
import { filtersFor, isAll, matches, press, stillOffered } from "./filters";
import { stockOf } from "./spools";

const spool = (line: string, color: string, state: SpoolState = "open", left = 1000) =>
  ({ brand: "Bambu Lab", line, color, hex: [], left, state }) as unknown as Spool;

// PLA: two open of which one is low, one sealed, one coming, one used up. PETG: open only. ABS: coming only. TPU: used up only.
const spools = [
  spool("PLA", "Black", "open", 50),
  spool("PLA", "Red"),
  spool("PLA", "Blue", "sealed"),
  spool("PLA", "Red", "ordered"),
  spool("PLA", "Gray", "finished", 0),
  spool("PETG", "White"),
  spool("ABS", "Azure", "ordered"),
  spool("TPU", "Clear", "finished", 0),
];
const stock = stockOf(spools, 200);
const PLA = "type:PLA";
const PETG = "type:PETG";
const after = (...ids: string[]) => ids.reduce((picked, id) => press(spools, stock, picked, id), [] as string[]).sort();
const shown = (picked: string[]) => spools.filter(s => matches(s, picked, [], stock));
const labels = (picked: string[]) => filtersFor(spools, stock, picked).map(f => f.label);

test("what each filter shows", () => {
  const colors = (...ids: string[]) => shown(ids).map(s => s.color);
  expect(colors()).toEqual(["Black", "Red", "Blue", "White"]);
  expect(colors("open")).toEqual(["Black", "Red", "White"]);
  expect(colors("sealed")).toEqual(["Blue"]);
  expect(colors("low")).toEqual(["Black"]);
  expect(colors("finished")).toEqual(["Gray", "Clear"]);
  expect(colors("finished", PLA)).toEqual(["Gray"]);
  expect(colors("sealed", "ordered")).toEqual(["Blue", "Red", "Azure"]);
});

test("a search matches every word, in any field", () => {
  const s = { ...spool("PLA", "Black"), place: "Dry box" };
  expect(matches(s, [], ["dry", "black"], stock)).toBe(true);
  expect(matches(s, [], ["dry", "red"], stock)).toBe(false);
});

test("searching for refill finds the unopened ones", () => {
  const sealed = { ...spool("PLA", "Black", "sealed"), refill: true };
  expect(matches(sealed, ["sealed"], ["refill"], stock)).toBe(true);
  expect(matches({ ...sealed, state: "open" }, [], ["refill"], stock)).toBe(false);
});

test("a second press releases a button, and All releases all but On the way", () => {
  expect(after(PLA, "sealed", "sealed")).toEqual([PLA]);
  expect(after(PLA, "sealed", "ordered", "all")).toEqual(["ordered"]);
  expect(isAll(after("ordered"))).toBe(true);
  expect(isAll(after("ordered", "open"))).toBe(false);
});

test("beside On the way, All can be switched off to see only what's coming", () => {
  const only = after("ordered", "all");
  expect(shown(only).map(s => s.color)).toEqual(["Red", "Azure"]);
  expect(isAll(only)).toBe(false);
  // All brings the rest back, and so does any other filter
  expect(after("ordered", "all", "all")).toEqual(["ordered"]);
  expect(after("ordered", "all", PLA)).toEqual(["ordered", PLA]);
  expect(after("ordered", "all", "sealed")).toEqual(["ordered", "sealed"]);
  // without On the way there would be nothing to see
  expect(after("ordered", "all", "ordered")).toEqual([]);
  expect(after("all")).toEqual([]);
  const arrived = spools.filter(s => s.state !== "ordered");
  expect(stillOffered(arrived, stockOf(arrived, 200), only)).toEqual([]);
});

test("open, sealed and finished take each other's place, and the material stays", () => {
  expect(after(PLA, "open", "sealed")).toEqual(["sealed", PLA]);
  expect(after(PLA, "sealed", "finished")).toEqual(["finished", PLA]);
  expect(after(PLA, "finished", "open")).toEqual(["open", PLA]);
});

test("a press releases what would leave it with nothing, and no more", () => {
  expect(after(PETG, "sealed")).toEqual(["sealed"]);
  expect(after("sealed", PETG)).toEqual([PETG]);
  expect(after(PLA, "low", "finished")).toEqual(["finished", PLA]);
  expect(after(PLA, "low", "sealed")).toEqual(["sealed", PLA]);
  expect(after(PLA, "open", "low")).toEqual(["low", "open", PLA]);
  expect(after(PLA, "finished", "low")).toEqual(["low", PLA]);
});

test("so does releasing one", () => {
  // the PETG isn't low, and it's what is left of the materials
  expect(press(spools, stock, [PLA, PETG, "low"], PLA)).toEqual([PETG]);
  const coming = [...spools, spool("PETG", "Green", "ordered")];
  const picked = press(coming, stock, ["sealed", "ordered"], PETG);
  expect(picked.sort()).toEqual(["ordered", "sealed", PETG]);
  expect(press(coming, stock, picked, "ordered")).toEqual([PETG]);
});

test("picking every material is the same as All", () => {
  expect(after(PLA, PETG)).toEqual([]);
  expect(after("ordered", PLA, PETG)).toEqual(["ordered", PETG, PLA]);
  expect(after("ordered", PLA, PETG, "type:ABS")).toEqual(["ordered"]);
});

test("On the way changes nothing else, and its materials come and go with it", () => {
  expect(after(PLA, "sealed", "ordered")).toEqual(["ordered", "sealed", PLA]);
  expect(labels([])).not.toContain("ABS");
  expect(labels(["ordered"])).toContain("ABS");
  expect(stillOffered(spools, stock, after("ordered", "type:ABS", "ordered"))).toEqual([]);
  expect(labels(["finished"])).toContain("TPU");
});

test("the numbers say what a press would show", () => {
  const numbers = (...picked: string[]) => labels(picked).filter(l => l.includes("("));
  expect(numbers()).toEqual(["Running low (1)", "Open (3)", "Sealed (1)", "On the way (2)", "Finished (2)"]);
  expect(numbers(PLA)).toEqual(["Running low (1)", "Open (2)", "Sealed (1)", "On the way (1)", "Finished (1)"]);
  // none of the PETG is sealed, so that press shows the sealed PLA
  expect(numbers(PETG)).toEqual(["Running low (1)", "Open (1)", "Sealed (1)", "On the way (0)", "Finished (2)"]);
});

test("whatever was pressed before, a press keeps its word", () => {
  // and the same with PETG on the way too
  for (const some of [spools, [...spools, spool("PETG", "Green", "ordered")]]) walk(some);
});

function walk(spools: Spool[]) {
  const stock = stockOf(spools, 200);
  const shown = (picked: string[]) => spools.filter(s => matches(s, picked, [], stock));
  const queue: string[][] = [[]];
  const seen = new Set([""]);
  for (const picked of queue) {
    expect(queue.length, "a pick is repeated").toBeLessThan(500);
    for (const { id, label } of filtersFor(spools, stock, picked)) {
      const next = stillOffered(spools, stock, press(spools, stock, picked, id));
      const isOn = !picked.includes(id) && id !== "all" && id !== "ordered";
      const found = shown(next).filter(s => s.state !== "ordered");
      // it shows something, as many as it said, and On the way is as it was
      expect(shown(next).length, `${picked} then ${id}`).toBeGreaterThan(0);
      if (isOn && label.includes("(")) expect(label, `${picked} then ${id}`).toContain(`(${found.length})`);
      if (id !== "ordered") expect(next.includes("ordered")).toBe(picked.includes("ordered"));
      const key = next.toSorted().join();
      if (!seen.has(key)) queue.push(next);
      seen.add(key);
    }
  }
  expect(seen.size).toBeGreaterThan(20);
}

test("with one material there's nothing to pick from", () => {
  expect(filtersFor([spools[1]], stock).map(f => f.label)).toEqual(["All", "Open (1)"]);
});
