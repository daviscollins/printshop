// Finds each tool a spot on the desk: clear of everything with words on it, but it may be half under the AMS
// or hang over the edge.
import { seeded } from "../lib/math";
import type { Point } from "./paw";
import { TOOLS, type ToolName } from "./tools";

export interface Box {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

/** A tool on the desk. */
export interface Bit {
  tool: ToolName;
  x: number;
  y: number;
  /** In degrees. */
  angle: number;
  scale: number;
  /** Points along its middle, and how far it reaches around them. */
  spine: Point[];
  reach: number;
}

export interface Surroundings {
  width: number;
  height: number;
  narrow: boolean;
  /** Nothing may lie on these. */
  blocked: Box[];
  /** Tools may stick out from under these. */
  covering: Box[];
}

const TRIES = 320;

const isIn = (box: Box, [x, y]: Point, margin: number) =>
  x > box.left - margin && x < box.right + margin && y > box.top - margin && y < box.bottom + margin;

export function layOut(
  order: ToolName[],
  { width, height, narrow, blocked, covering }: Surroundings,
  seed: number,
): Bit[] {
  const random = seeded(seed ^ (Math.round(width) * 7919));
  const scale = narrow ? 0.72 : width < 1000 ? 0.84 : 1;
  const count = narrow ? 2 : width < 1000 ? 4 : 5;
  const bits: Bit[] = [];

  const spineOf = (x: number, y: number, angle: number, length: number, thickness: number): Point[] => {
    const parts = Math.max(1, Math.ceil(length / Math.max(14, thickness * 0.7)));
    const radians = (angle * Math.PI) / 180;
    const straight = Math.max(0, length - thickness);
    return Array.from({ length: parts + 1 }, (_, i) => {
      const along = (i / parts - 0.5) * straight;
      return [x + Math.cos(radians) * along, y + Math.sin(radians) * along];
    });
  };
  const fits = ({ x, y, spine, reach }: Bit) => {
    if (spine.some(p => blocked.some(box => isIn(box, p, reach)))) return false;
    const hidden = spine.filter(
      p => p[0] < 4 || p[1] > height - 4 || p[0] > width - 4 || covering.some(box => isIn(box, p, -2)),
    );
    if (hidden.length > spine.length * 0.4 || covering.some(box => isIn(box, [x, y], reach * 0.5))) return false;
    return !bits.some(other =>
      other.spine.some(a =>
        spine.some(b => Math.hypot(a[0] - b[0], a[1] - b[1]) < other.reach + reach + (narrow ? 10 : 34)),
      ),
    );
  };

  for (const tool of order) {
    if (bits.length >= count) break;
    const length = TOOLS[tool].length * scale;
    const thickness = TOOLS[tool].thickness * scale;
    // The first ones lie near an edge, where a cat can get at them
    const nearEdge = bits.length < (narrow ? 1 : 2);
    for (let i = 0; i < TRIES; i++) {
      const edge = random();
      const inset = length * (0.18 + random() * 0.3) + 8;
      const x = !nearEdge || edge < 0.6 ? random() * width : edge < 0.8 ? inset : width - inset;
      const y = nearEdge && edge < 0.6 ? height - inset : 40 + random() * (height - 40);
      const angle = random() * 360;
      const bit: Bit = {
        tool,
        x,
        y,
        angle,
        scale,
        spine: spineOf(x, y, angle, length, thickness),
        reach: thickness / 2 + 3,
      };
      if (fits(bit)) {
        bits.push(bit);
        break;
      }
    }
  }
  return bits;
}
