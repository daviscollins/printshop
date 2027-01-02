import { expect, test } from "vitest";
import { signOf, workOut } from "./sums";

test("adds, takes off, multiplies and divides", () => {
  expect(workOut("820-45")).toBe(775);
  expect(workOut("775+200")).toBe(975);
  expect(workOut("820-45-12")).toBe(763);
  expect(workOut("3*7.50")).toBe(22.5);
  expect(workOut("1012 - 232")).toBe(780);
  expect(workOut("820-900")).toBe(-80);
  expect(workOut("775")).toBe(775);
});

test("times and divide go first", () => {
  expect(workOut("1000-3*250")).toBe(250);
  expect(workOut("100+50/2-5")).toBe(120);
  expect(workOut("100/5*2")).toBe(40);
});

test("a sum that starts with a sign counts on from what was there", () => {
  expect(workOut("-45", "820")).toBe(775);
  expect(workOut("+45", "820")).toBe(865);
  expect(workOut("-45", "")).toBeNull();
});

test("signs mean what they look like", () => {
  expect(workOut("3x250")).toBe(750);
  expect(workOut("3×250")).toBe(750);
  expect(workOut("100÷4")).toBe(25);
  expect(workOut("820−45")).toBe(775);
  expect(["-", "x", "÷", "e", "5", "Enter", "."].map(signOf)).toEqual(["-", "*", "/", "", "", "", ""]);
});

test("rounds to two decimals", () => {
  expect(workOut("100/3")).toBe(33.33);
  expect(workOut("0.1+0.2")).toBe(0.3);
  expect(String(workOut("0*5-0"))).toBe("0");
});

test("a comma is a decimal only where that's how they're written", () => {
  expect(workOut("7,5*2", "", true)).toBe(15);
  expect(workOut("1,000-45")).toBeNull();
});

test("what can't be worked out is refused", () => {
  for (const text of ["820-", "820--45", "5/0", "0/0", "(5+5)*2", "820-45g", "1.2.3+1", "*5", "-", ""])
    expect(workOut(text), text).toBeNull();
});
