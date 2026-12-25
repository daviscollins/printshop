import { expect, test } from "vitest";
import type { Job } from "../types";
import { cutAt, layersIn, printedLayers } from "./layers";

const job = (j: Partial<Job>) => ({ layer: 0, layers: 0, pct: 0, ...j }) as Job;

test("a sliver at the top is a layer, a rounding error isn't", () => {
  expect(layersIn(10, 0.2)).toBe(50);
  expect(layersIn(10.001, 0.2)).toBe(50);
  expect(layersIn(10.1, 0.2)).toBe(51);
  expect(layersIn(0, 0.2)).toBe(1);
});

test("the cut goes through the middle of a layer, and the last one isn't cut", () => {
  expect(cutAt(10, 50, 0.2)).toBeCloseTo(1.92);
  expect(cutAt(50, 50, 0.2)).toBeGreaterThan(1e6);
});

test("progress is counted in the model's own layers", () => {
  expect(printedLayers(job({ layer: 25, layers: 100 }), 10, 0.2)).toEqual({ layer: 13, sure: true });
  expect(printedLayers(job({ pct: 50 }), 10, 0.2)).toEqual({ layer: 25, sure: false });
  expect(printedLayers(job({ layer: 0, layers: 100 }), 10, 0.2).layer).toBe(1);
});
