import { test, describe, expect, it } from "vitest";
import { disc, fill, paint, stops, swatch, turning } from "./paint";

const two = ["#418FDE", "#70C884"];

describe("colors", () => {
  it("blends a gradient as before", () => {
    expect(fill(two)).toBe("linear-gradient(135deg,#418FDE,#70C884)");
    expect(paint({ hex: two, line: "PLA Silk" }).css).toBe(fill(two));
  });
  it("splits side by side colors into equal hard-edged parts, in order", () => {
    expect(disc(two, true)).toBe("conic-gradient(from 180deg,#418FDE 0% 50%,#70C884 50% 100%)");
    expect(fill(two, true)).toBe("linear-gradient(180deg,#418FDE 0% 50%,#70C884 50% 100%)");
    // a roll seen from the side shows a color shift instead, see below
    expect(stops(two, true).map(s => s.at)).toEqual([0, 0.24, 0.34, 0.4, 0.56, 1]);
    expect(paint({ hex: two, line: "PLA Silk", split: true }).side).toBe(fill(two, true));
  });
  it("knows a split from Bambu's color code", () => {
    expect(swatch({ hex: two, code: "T4" })).toBe(disc(two, true));
    expect(swatch({ hex: two, code: "M8" })).toBe(fill(two));
  });
  it("leaves one color as it was", () => {
    expect(paint({ hex: ["#418FDE"], line: "PLA Basic", split: true }).css).toBe("linear-gradient(#418FDE,#418FDE)");
  });
});

describe("finishes and flecks", () => {
  const one = (line: string, look = {}) => paint({ hex: ["#418FDE"], line, ...look });

  it("gives Galaxy white glitter until it has colors", () => {
    expect(one("PLA Galaxy", { glitter: [] }).flecks).toEqual([{ kind: "glitter", colors: ["#FFFFFF"] }]);
    expect(one("PLA Galaxy", { glitter: ["#00FF00"] }).flecks[0].colors).toEqual(["#00FF00"]);
  });
  it("makes metallic a shimmer of its own", () => {
    expect(one("PLA Metal").flecks.map(f => f.kind)).toEqual(["shimmer"]);
    expect(one("PLA", { finish: "metallic", shimmer: "#FFD700" }).flecks[0].colors).toEqual(["#FFD700"]);
  });
  it("draws specks and fiber", () => {
    expect(one("PLA", { specks: ["#000000"], fiber: true }).flecks.map(f => f.kind)).toEqual(["specks", "fiber"]);
  });
  it("leaves a plain spool as it was", () => {
    expect([one("PLA Basic").flecks, one("PLA Basic").shine, one("PLA Silk").shine]).toEqual([[], 0.38, 0.85]);
    expect([one("PETG HF").shine, one("ABS").shine, one("PLA Matte").shine]).toEqual([0.55, 0.28, 0.1]);
  });
});

it("makes Glow filament glow in its own color, and any other that's set to", () => {
  expect(paint({ hex: ["#A1FFAC"], line: "PLA Glow" }).glow).toBe("#A1FFAC");
  expect(paint({ hex: ["#FF0000"], line: "PETG", finish: "glow" }).glow).toBe("#FF0000");
  expect(paint({ hex: ["#FF0000"], line: "PLA Basic" }).glow).toBeUndefined();
});

test("a color shift on a roll is one color, with the other where the light falls", () => {
  const { wound, side } = paint({ hex: ["#418FDE", "#70C884"], split: true, line: "PLA Silk" });
  expect(wound).toBe("linear-gradient(180deg,#418FDE 0%,#418FDE 16%,#70C884 34%,#70C884 48%,#418FDE 76%,#418FDE 100%)");
  expect(wound).not.toBe(side);
  const gradient = paint({ hex: ["#418FDE", "#70C884"], line: "PLA Silk" });
  expect(gradient.wound).toBe(gradient.side);
});

test("on a spool the other color is only where the light falls, and swatches stay split", () => {
  const shift = paint({ hex: ["#418FDE", "#70C884"], split: true, line: "PLA Silk" });
  expect(shift.face).toBe("linear-gradient(#418FDE,#418FDE)");
  expect(shift.turn).toBe(
    "conic-gradient(from calc(var(--sheen) - 90deg),#70C88400 10%,#70C884 20%,#70C884 30%,#70C88400 40%," +
      "#70C88400 60%,#70C884 70%,#70C884 80%,#70C88400 90%)",
  );
  expect(shift.css).toBe(disc(["#418FDE", "#70C884"], true));
  expect(turning(["#111111", "#222222", "#333333"])).toContain("#222222 20%,#333333 30%");
  const gradient = paint({ hex: ["#418FDE", "#70C884"], line: "PLA Silk" });
  expect([gradient.face, gradient.turn]).toEqual(["linear-gradient(180deg,#418FDE 12%,#70C884 88%)", undefined]);
  expect(gradient.glare).toBeLessThan(shift.glare);
});
