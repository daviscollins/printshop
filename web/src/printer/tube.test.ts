import { expect, test } from "vitest";
import { tubePath } from "./tube";

const route = { x: 280, y: 440, up: false, left: 0, right: 1000, others: [] };
const end = (path: string) => path.split(" ").slice(-2).map(Number);

test("a tube leaves by the nearer side", () => {
  expect(end(tubePath(route))[0]).toBe(-8);
  expect(end(tubePath({ ...route, x: 720 }))[0]).toBe(1008);
});

test("it keeps above what lies below it, but only where it passes", () => {
  const label = { left: 50, right: 380, top: 495 };
  expect(end(tubePath(route))[1]).toBeGreaterThan(495);
  expect(end(tubePath({ ...route, others: [label] }))[1]).toBe(484);
  expect(end(tubePath({ ...route, x: 720, others: [label] }))[1]).toBeGreaterThan(495);
});

test("from an AMS lite it goes up", () => {
  expect(end(tubePath({ ...route, up: true }))[1]).toBeLessThan(440);
});
