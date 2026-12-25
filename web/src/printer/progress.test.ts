import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { Job } from "../types";
import { progressOf, titleOf } from "./progress";

beforeEach(() => void vi.useFakeTimers({ now: new Date(2026, 2, 10, 22, 30) }));
afterEach(() => void vi.useRealTimers());

const job: Job = { name: "Lid", pct: 41.6, mins: 57, paused: false, preparing: false, layer: 5, layers: 26 };

test("says when it'll be done, unless it's paused", () => {
  expect(progressOf(job)).toMatch(/^57 min left, done at 11:27\sPM$/);
  expect(progressOf({ ...job, mins: 120 })).toMatch(/^2 h 0 min left, done tomorrow at 12:30\sAM$/);
  expect(progressOf({ ...job, paused: true })).toBe("Paused, 57 min left");
  expect(progressOf({ ...job, mins: null })).toBe("Printing");
  expect(progressOf({ ...job, preparing: true })).toBe("Getting ready");
});

test("the browser tab's title", () => {
  expect(titleOf(job, false)).toBe("42% – printshop");
  expect(titleOf({ ...job, paused: true }, false)).toBe("Paused, 42% – printshop");
  expect([titleOf(null, true), titleOf(null, false)]).toEqual(["Print ended – printshop", "printshop"]);
});
