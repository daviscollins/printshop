import { expect, test } from "vitest";
import type { Spool } from "../types";
import { fearAt, moodOf, readsEmpty, SHIVER, shiverAt } from "./moods";

const spool = (s: Partial<Spool>) => ({ left: 20, state: "open", empty: "", in_print: false, ...s }) as Spool;

test("a nearly empty spool shivers, is scared when it isn't printing, and is super at 0 g", () => {
  const moods = [{ in_print: true }, {}, { in_print: true, left: 0 }, { left: 0 }, { left: 31 }, { left: 30 }];
  expect(moods.map(s => moodOf(spool(s), 30))).toEqual(["shaky", "scared", "super", "", "", "scared"]);
});

test("no mood for a spool that ran out, isn't open, or with the weight set to 0", () => {
  expect(moodOf(spool({ in_print: true, left: 0, empty: "2026-12-27" }), 30)).toBe("");
  expect(moodOf(spool({ state: "finished" }), 30)).toBe("");
  expect(moodOf(spool({ left: 0, in_print: true }), 0)).toBe("");
});

test("a spool is only asked about once its print is over", () => {
  expect(readsEmpty(spool({ left: 0 }))).toBe(true);
  expect(readsEmpty(spool({ left: 0, in_print: true }))).toBe(false);
  expect(readsEmpty(spool({ left: 20, empty: "2026-12-27" }))).toBe(true); // it ran out, whatever the estimate says
  expect(readsEmpty(spool({ left: 20 }))).toBe(false);
  expect(readsEmpty(spool({ left: 0, state: "finished" }))).toBe(false);
});

test("fear grows as the mouse comes closer", () => {
  const fears = [400, 230, 150, 80, 30, 0].map(fearAt);
  expect(fears.slice(0, 2)).toEqual([0, 0]);
  expect(fears.slice(4)).toEqual([1, 1]);
  expect(fears).toEqual([...fears].sort((a, b) => a - b));
});

test("a shiver starts and ends still, then rests", () => {
  expect(shiverAt(0)).toBeCloseTo(0);
  expect(shiverAt(SHIVER.lasts * 0.99)).toBeLessThan(0.01);
  expect(shiverAt(SHIVER.lasts * 0.3)).toBeGreaterThan(0.4);
  expect(shiverAt(SHIVER.lasts + 0.5)).toBe(0);
});
