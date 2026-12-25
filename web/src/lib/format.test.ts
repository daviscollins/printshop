import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { ago, kilograms, listed, minutes, plural, searchWords, slug, stem, today } from "./format";

beforeEach(() => void vi.useFakeTimers({ now: new Date(2026, 2, 10, 23, 30) }));
afterEach(() => void vi.useRealTimers());

test("dates go by the reader's own day, even just before midnight", () => {
  expect(today()).toBe("2026-03-10");
  expect(["2026-03-11", "2026-03-10", "2026-03-09", "2026-02-10", "2025-12-10"].map(ago)).toEqual([
    "today",
    "today",
    "yesterday",
    "28 days ago",
    "3 months ago",
  ]);
});

test("amounts", () => {
  expect([plural(1, "file"), plural(0, "file")]).toEqual(["1 file", "0 files"]);
  expect([kilograms(999), kilograms(1500)]).toEqual(["999 g", "1.5 kg"]);
  expect([minutes(59), minutes(125), minutes(119.7)]).toEqual(["59 min", "2 h 5 min", "2 h 0 min"]);
});

test("names", () => {
  expect(listed("Lid", "", undefined, "v2")).toBe("Lid, v2");
  expect(stem("Parts/lid v2.1.3mf")).toBe("lid v2.1");
  expect([slug("floppy eggs"), slug("lid - v2")]).toEqual(["floppy-eggs", "lid-v2"]);
  expect(searchWords("  Dry  BOX ")).toEqual(["dry", "box"]);
});
