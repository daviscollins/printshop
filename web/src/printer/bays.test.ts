import { expect, test } from "vitest";
import type { AmsUnit } from "../types";
import { airOf, feedsOf, rowsOf, sharedColumns, zonesOf } from "./bays";

const unit = (count: number, built_in: boolean) =>
  ({ built_in, slots: Array.from({ length: count }, (_, i) => ({ n: i + 1 })) }) as AmsUnit;
const numbers = (unit: AmsUnit) => rowsOf(unit).map(row => row.map(slot => slot.n));

test("a built-in AMS has its even slots behind its odd ones, as the real ones do", () => {
  expect(numbers(unit(9, true))).toEqual([
    [2, 4, 6, 8],
    [1, 3, 5, 7, 9],
  ]);
  expect(numbers(unit(7, true))).toEqual([
    [2, 4, 6],
    [1, 3, 5, 7],
  ]);
});

test("any other AMS has one row", () => {
  expect(numbers(unit(4, false))).toEqual([[1, 2, 3, 4]]);
  expect(numbers(unit(1, false))).toEqual([[1]]);
});

test("zones are named by their slots, the bigger one as the rest", () => {
  const zone = (...slots: number[]) => ({ slots, humidity: 20, temp: 25, drying: 0 });
  const zoned = (...zones: ReturnType<typeof zone>[]) => ({ zones }) as AmsUnit;
  expect(zonesOf(zoned(zone(6, 8), zone(1, 2, 3, 4, 5, 7, 9))).map(z => z.name)).toEqual([
    "Slots 6 and 8",
    "Other slots",
  ]);
  expect(zonesOf(zoned(zone(1, 2), zone(3, 4))).map(z => z.name)).toEqual(["Slots 1 and 2", "Slots 3 and 4"]);
  expect(zonesOf(zoned())).toEqual([]);
});

test("the air is said for the unit, or for each of its zones", () => {
  const zones = [
    { slots: [6, 8], humidity: 27, temp: 20.6, drying: 90 },
    { slots: [1, 2, 3, 4, 5, 7, 9], humidity: 28, temp: null, drying: 0 },
  ];
  const plain = { humidity: 18.4, temp: 34, drying: 0 };
  expect(airOf(plain as AmsUnit)).toEqual(["18%, 34 °C"]);
  expect(airOf({ humidity: null, temp: null, drying: 45 } as AmsUnit)).toEqual(["Drying, 45 min left"]);
  expect(airOf({ humidity: null, temp: null, drying: 0, zones } as unknown as AmsUnit)).toEqual([
    "Slots 6 and 8: 27%, 21 °C, drying, 1 h 30 min left",
    "Other slots: 28%",
  ]);
});

test("an external unit beside a rack of tools feeds tool 1", () => {
  expect(feedsOf({ feeds: "tool1" } as AmsUnit)).toBe("Tool 1");
  expect(feedsOf({ feeds: "" } as AmsUnit)).toBe("");
});

test("units share three columns at most, with room beside an AMS for one that holds a single spool", () => {
  const shared = (...counts: number[]) => sharedColumns(counts.map(n => unit(n, n > 4)));
  expect([shared(9), shared(9, 4, 4, 1), shared(7, 1)]).toEqual([3, 3, 3]);
  expect([shared(4), shared(4, 4), shared(4, 1), shared(4, 1, 1)]).toEqual([2, 2, 3, 3]);
  expect([shared(), shared(1), shared(1, 1)]).toEqual([1, 1, 2]);
});
