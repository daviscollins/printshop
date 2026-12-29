import { expect, test } from "vitest";
import { scatter, seeded } from "./math";

test("scattered dots keep apart, also across the edges and from what's there", () => {
  const taken = [{ x: 1, y: 1, size: 3 }];
  const dots = scatter(Array(200).fill(1), 100, 2, taken, seeded(1));
  expect(dots.length).toBeGreaterThan(150);
  const across = (a: number, b: number) => Math.min(Math.abs(a - b), 100 - Math.abs(a - b));
  const all = [...taken, ...dots];
  for (const [i, a] of all.entries())
    for (const b of all.slice(i + 1))
      expect(Math.hypot(across(a.x, b.x), across(a.y, b.y))).toBeGreaterThanOrEqual(2 * (a.size + b.size));
});

test("dots that don't fit are left out", () => {
  expect(scatter(Array(50).fill(10), 40, 2, [], seeded(1)).length).toBeLessThan(5);
});
