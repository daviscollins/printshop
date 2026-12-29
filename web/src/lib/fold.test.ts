import { expect, test } from "vitest";
import { foldTime, roomFor } from "./fold";

test("a whole fold takes under 0.4 s, both ways", () => {
  expect(foldTime(0, 450, 450)).toBe(340);
  expect(foldTime(450, 0, 450)).toBe(340);
});

test("turned around, it takes as long as what's left, but never snaps", () => {
  expect(foldTime(300, 0, 400)).toBe(255);
  expect(foldTime(20, 0, 400)).toBe(153);
});

test("nothing to move takes no time", () => {
  expect(foldTime(0, 0, 0)).toBe(0);
  expect(foldTime(400, 400, 400)).toBe(0);
});

test("a page that gets shorter than it's scrolled keeps the difference", () => {
  expect(roomFor(1500, 1000)).toBe(500);
  expect(roomFor(1499.2, 1000)).toBe(500);
});

test("room goes away as it's scrolled up, and there's none in the middle of a page", () => {
  expect(roomFor(1200, 1000)).toBe(200);
  expect(roomFor(1000, 1000)).toBe(0);
  expect(roomFor(700, 1000)).toBe(0);
});
