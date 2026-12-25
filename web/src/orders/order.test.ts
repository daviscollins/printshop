import { expect, test } from "vitest";
import { combine, partLook, quantityFor, type ReadItem, type Reading } from "./order";

const item = (i: Partial<ReadItem>): ReadItem => ({
  sku: "A",
  color: "Red",
  line: "PLA Basic",
  hex: [],
  total: 1000,
  qty: 1,
  check: "",
  have: 0,
  coming: 0,
  ...i,
});
const reading = (r: Partial<Reading>): Reading => ({ order: "", date: "", items: [], unsure: [], ...r });

test("overlapping screenshots of one order count an item once", () => {
  const { items, numbers } = combine([
    reading({ order: "US1", items: [item({ qty: 2 })] }),
    reading({ items: [item({ qty: 2 }), item({ sku: "B" })] }),
  ]);
  expect(numbers).toEqual(["US1"]);
  expect(items.map(i => [i.sku, i.qty])).toEqual([
    ["A", 2],
    ["B", 1],
  ]);
  expect(items[0].check).toMatch(/counted once/);
});

test("different orders add up", () => {
  const { items } = combine([
    reading({ order: "US1", items: [item({ qty: 2 })] }),
    reading({ order: "US2", items: [item({ qty: 1 })] }),
  ]);
  expect(items.map(i => i.qty)).toEqual([3]);
});

test("a refill and a spool of the same color stay apart", () => {
  expect(combine([reading({ items: [item({}), item({ refill: true })] })]).items).toHaveLength(2);
});

test("only accessories are picked from an order whose spools were imported before", () => {
  const { items, onlyParts } = combine([
    reading({ before: { added: "2026-01-02", spools: 1 }, items: [item({}), item({ sku: "P", part: "plate" })] }),
  ]);
  expect(onlyParts).toBe(true);
  expect(items.map(i => i.qty)).toEqual([0, 1]);
});

test("what the library has is skipped when the order is here already", () => {
  const [found] = combine([reading({ items: [item({ qty: 3, have: 1 })] })]).items;
  expect([quantityFor(found, "ordered"), quantityFor(found, "sealed")]).toEqual([3, 2]);
});

test("an accessory is drawn by what its name says", () => {
  expect(partLook(item({ part: "plate", line: "Textured PEI Plate", color: "" })).surface).toBe("textured");
  expect(partLook(item({ part: "nozzle", line: "Hotend", color: "hardened steel" })).material).toBe("Hardened steel");
});
