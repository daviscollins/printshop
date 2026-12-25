import { expect, test } from "vitest";
import { cartPage } from "./paging";

test("three rows, whatever the columns", () => {
  expect([1, 2, 3].map(cols => cartPage(30, cols, 0).end)).toEqual([3, 6, 9]);
  expect([1, 2, 3].map(cols => cartPage(11, cols, 0).pages)).toEqual([4, 2, 2]);
});

test("the last cart holds what's left", () => {
  expect(cartPage(11, 3, 9)).toEqual({
    page: 1,
    pages: 2,
    size: 9,
    start: 9,
    end: 11,
    label: "Page 2 of 2",
    range: "10–11 of 11 projects",
  });
});

test("one cart when they all fit", () => {
  expect([0, 1, 6, 7].map(n => cartPage(n, 2, 0).pages)).toEqual([1, 1, 1, 2]);
});

test("stays within the carts there are", () => {
  expect(cartPage(11, 3, 50).page).toBe(1);
  expect(cartPage(9, 3, 9).page).toBe(0);
  expect(cartPage(30, 3, -9).page).toBe(0);
});

test("keeps the place when the columns change", () => {
  // project ten (counted from 0: 9) stays in view going from three columns to two to one
  for (const cols of [3, 2, 1]) {
    const p = cartPage(30, cols, 9);
    expect(p.start <= 9 && 9 < p.end).toBe(true);
  }
});
