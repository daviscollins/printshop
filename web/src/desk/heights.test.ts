import { expect, test } from "vitest";
import { measured, tallest } from "./heights";

test("the desk is as tall as its tallest printer needs, and one printer's is left alone", () => {
  let heights = measured({ width: 0, of: {} }, 1100, "first", 400);
  heights = measured(heights, 1100, "b", 440);
  expect(tallest(heights, ["first", "b"])).toBe(440);
  expect(tallest(heights, ["first", "c"])).toBe(400); // b was removed
  expect(tallest(heights, ["first"])).toBe(0);
  expect(measured(heights, 360, "first", 700)).toEqual({ width: 360, of: { first: 700 } });
});
