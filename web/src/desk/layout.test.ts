import { expect, test } from "vitest";
import { isClear, layOut, toolsFor, type Box, type Surroundings } from "./layout";
import { TOOLS, type ToolName } from "./tools";

const order = Object.keys(TOOLS) as ToolName[];
const seeds = Array.from({ length: 40 }, (_, i) => i * 7919);
const lamp: Box = { left: 0, top: 0, right: 1400, bottom: 62 };
const ams: Box = { left: 140, top: 160, right: 780, bottom: 450 };
const desk: Surroundings = { width: 1400, height: 540, narrow: false, blocked: [lamp, ams] };
const print: Box = { left: 820, top: 120, right: 1260, bottom: 420 };

test("no tool lies on anything that's in use", () => {
  for (const seed of seeds) {
    const blocked = [...desk.blocked, print];
    const bits = layOut(order, { ...desk, blocked }, seed, toolsFor(desk));
    expect(bits.length).toBeGreaterThan(0);
    for (const { spine, reach } of bits)
      for (const [x, y] of spine)
        for (const box of blocked) {
          const inside = x > box.left && x < box.right && y > box.top && y < box.bottom;
          expect(inside).toBe(false);
          const near = [Math.max(box.left - x, 0, x - box.right), Math.max(box.top - y, 0, y - box.bottom)];
          expect(Math.hypot(...near)).toBeGreaterThanOrEqual(reach);
        }
  }
});

test("only what's in the way of something new moves", () => {
  for (const seed of seeds) {
    const before = layOut(order, desk, seed, 5);
    const blocked = [...desk.blocked, print];
    const clear = before.filter(bit => isClear(bit, blocked));
    const after = layOut(order, { ...desk, blocked }, seed, before.length, clear);
    expect(after.slice(0, clear.length)).toEqual(clear);
    expect(after.every(bit => isClear(bit, blocked))).toBe(true);
    expect(new Set(after.map(bit => bit.tool)).size).toBe(after.length);
  }
});

test("a desk with no room stays empty", () => {
  const full = { left: -200, top: -200, right: 1600, bottom: 800 };
  expect(layOut(order, { ...desk, blocked: [full] }, 1, 5)).toEqual([]);
});
