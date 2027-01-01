import { test, describe, expect, it } from "vitest";
import { boxLabel, disc, fill, paint, strand, swatch } from "./paint";

const two = ["#418FDE", "#70C884"];

describe("colors", () => {
  it("blends a gradient as before", () => {
    expect(fill(two)).toBe("linear-gradient(135deg,#418FDE,#70C884)");
    expect(paint({ hex: two, line: "PLA Silk" }).css).toBe(fill(two));
  });
  it("splits side by side colors into equal hard-edged parts, in order", () => {
    expect(disc(two, true)).toBe("conic-gradient(from 180deg,#418FDE 0% 50%,#70C884 50% 100%)");
    expect(fill(two, true)).toBe("linear-gradient(180deg,#418FDE 0% 50%,#70C884 50% 100%)");
    expect(paint({ hex: two, line: "PLA Silk", split: true }).side).toBe(fill(two, true));
  });
  it("knows a split from Bambu's color code", () => {
    expect(swatch({ hex: two, code: "T4" })).toBe(disc(two, true));
    expect(swatch({ hex: two, code: "M8" })).toBe(fill(two));
  });
  it("lays only two colors side by side, and blends more", () => {
    const three = [...two, "#FFFFFF"];
    expect(disc(three, true)).toBe(fill(three));
    expect(paint({ hex: three, line: "PLA Silk", split: true })).toEqual(paint({ hex: three, line: "PLA Silk" }));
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

test("dual color on a roll in the AMS is both colors on every winding", () => {
  const { wound, side } = paint({ hex: two, split: true, line: "PLA Silk" });
  expect(wound).toBe("repeating-linear-gradient(90deg,#418FDE 0 2.5px,#70C884 0 5px)");
  expect(wound).not.toBe(side);
  expect(strand(two)).toBe("linear-gradient(90deg,#418FDE 50%,#70C884 0)");
  const gradient = paint({ hex: two, line: "PLA Silk" });
  expect(gradient.wound).toBe(gradient.side);
});

test("on a spool seen face on, the other color is where the light falls, and swatches stay split", () => {
  const spool = paint({ hex: two, split: true, line: "PLA Silk" });
  expect(spool.face).toBe("linear-gradient(#418FDE,#418FDE)");
  expect(spool.turn).toBe(
    "conic-gradient(from calc(var(--sheen) - 90deg),#70C88400 10%,#70C884 20%,#70C884 30%,#70C88400 40%," +
      "#70C88400 60%,#70C884 70%,#70C884 80%,#70C88400 90%)",
  );
  expect(spool.css).toBe(disc(two, true));
  const gradient = paint({ hex: two, line: "PLA Silk" });
  expect([gradient.face, gradient.turn]).toEqual(["linear-gradient(180deg,#418FDE 12%,#70C884 88%)", undefined]);
});

test("a box's label gets smaller only when its longest word has no room", () => {
  const widthOf = (word: string, size: number) => (word.length * size) / 2;
  expect(boxLabel("PLA Basic", widthOf)).toEqual({ text: "PLA Basic", size: 9.5 });
  expect(boxLabel("Support for PLA/PETG", widthOf)).toEqual({ text: "Support", size: 9.5 });
  const { size } = boxLabel("PLA Translucent", widthOf);
  expect(size).toBeLessThan(9.5);
  expect(widthOf("Translucent", size)).toBeCloseTo(43);
});
