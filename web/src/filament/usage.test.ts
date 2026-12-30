import { expect, test } from "vitest";
import type { UsageLine } from "../types";
import { monthOf, months, pastOf, rowsBy, sumOf } from "./usage";

const at = (date: string) =>
  Temporal.PlainDate.from(date).toZonedDateTime(Temporal.Now.timeZoneId()).epochMilliseconds / 1000 + 43_200;
const line = (fields: Partial<UsageLine>): UsageLine => ({
  at: at("2026-12-10"),
  grams: 10,
  line: "PLA Basic",
  color: "Red",
  hex: ["#FF0000"],
  spool: "r",
  print: "p",
  name: "",
  file: "",
  project: "",
  failed: false,
  cost: 0.2,
  ...fields,
});
const green = { line: "PETG Basic", color: "Green", hex: ["#00FF00"], spool: "g" };
const unknown = { line: "", color: "", hex: [], spool: null };
const shown = (rows: { name: string; grams: number }[]) => rows.map(r => [r.name, r.grams]);

const lines = [
  line({ grams: 30, file: "Lamp/shade.3mf", project: "Lamp" }),
  line({ ...unknown, grams: 90, cost: null }),
  line({ ...green, grams: 40, file: "Box/lid.3mf", project: "Box" }),
  line({ line: "PLA Silk", grams: 5, file: "loose.stl" }),
  line({ grams: 25, file: "Lamp/foot.3mf", project: "Lamp" }),
];

test("by color, material and project, most used first and what isn't known last", () => {
  expect(shown(rowsBy("color", lines))).toEqual([
    ["Red", 55],
    ["Green", 40],
    ["Red", 5],
    ["Unknown", 90],
  ]);
  expect(rowsBy("color", lines).map(r => r.about)).toEqual(["PLA Basic", "PETG Basic", "PLA Silk", ""]);
  expect(shown(rowsBy("material", lines))).toEqual([
    ["PLA Basic", 55],
    ["PETG Basic", 40],
    ["PLA Silk", 5],
    ["Unknown", 90],
  ]);
  expect(shown(rowsBy("project", lines))).toEqual([
    ["Lamp", 55],
    ["Box", 40],
    ["No project", 95],
  ]);
});

test("projects in folders of folders are added up apart, also when they're called the same", () => {
  const nested = [
    line({ grams: 5, file: "Gifts/Leo/Tag/stl/tag.stl", project: "Gifts/Leo/Tag" }),
    line({ grams: 7, file: "Gifts/Mia/Tag/tag.stl", project: "Gifts/Mia/Tag" }),
    line({ grams: 2, file: "Gifts/Leo/Tag/hole.stl", project: "Gifts/Leo/Tag" }),
    line({ grams: 1, file: "Lamp/shade.3mf", project: "Lamp" }),
  ];
  expect(rowsBy("project", nested).map(r => [r.name, r.about, r.grams])).toEqual([
    ["Tag", "Gifts/Leo", 7],
    ["Tag", "Gifts/Mia", 7],
    ["Lamp", "", 1],
  ]);
});

test("a sum has its colors, and says what had no price", () => {
  const sum = sumOf(lines);
  expect([sum.grams, sum.unpriced, sum.cost.toFixed(2)]).toEqual([190, 90, "0.80"]);
  expect(shown(sum.bands)).toEqual([
    ["Red", 55],
    ["Green", 40],
    ["Red", 5],
    ["Unknown", 90],
  ]);
});

test("every month since the first, also the empty ones", () => {
  const list = months([line({ at: at("2026-09-30") }), line({ at: at("2026-12-01"), grams: 7 })], at("2026-12-27"));
  expect(list.map(m => [m.id, m.grams])).toEqual([
    ["2026-09", 10],
    ["2026-10", 0],
    ["2026-11", 0],
    ["2026-12", 7],
  ]);
  expect(months([])).toEqual([]);
  expect(monthOf(at("2026-01-01"))).toBe("2026-01");
});

test("a spool's past: a print once, what isn't recorded, and what was left", () => {
  const spool = { id: "r", total: 1000, left: 12, opened: "2026-09-08", finished: "2026-12-27" };
  const usage = {
    since: 0,
    lines: [
      line({ print: "a", grams: 100, file: "Lamp/shade.3mf", project: "Lamp", at: 10 }),
      line({ print: "a", grams: 50, file: "Lamp/shade.3mf", project: "Lamp", at: 10 }),
      line({ print: "b", grams: 200, name: "gear", at: 30 }),
      line({ print: "", grams: 8, at: 20 }),
      line({ ...green, print: "b", grams: 99, at: 30 }),
    ],
    wins: [{ at: 30, spool: "r", print: "b", name: "gear", file: "" }],
  };
  const past = pastOf(spool, usage);
  expect(shown(past.uses)).toEqual([
    ["gear", 200],
    ["Taken off by hand", 8],
    ["Lamp", 150],
  ]);
  expect([past.recorded, past.lost, past.left, past.wins, past.days]).toEqual([358, 630, 12, 1, 110]);
  // More recorded than is missing, since the printer's figures are estimates
  expect(pastOf({ ...spool, left: 900 }, usage).lost).toBe(0);
  expect(pastOf({ ...spool, opened: "" }, null)).toMatchObject({ uses: [], days: 0, wins: 0 });
});
