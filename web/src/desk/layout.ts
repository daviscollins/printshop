// Finds each tool a spot on the desk: out in the open, well clear of everything that's there to be read or used. It may
// hang over the edge a little.
import { seeded } from "../lib/math";
import type { Point } from "./paw";
import { TOOLS, type Tool, type ToolName } from "./tools";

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
  /** Nothing may lie on these, or right up against them. */
  blocked: Box[];
}

const TRIES = 320;
/** Farther than this from anything is as good as it gets, in pixels. */
const ROOMY = 70;
/** How much luck there is in it, so it doesn't look arranged. */
const LUCK = 30;

/** How far a tool is from the closest of these boxes. Below 0 it touches one. */
const roomAround = ({ spine, reach }: Bit, boxes: Box[]) =>
  Math.min(
    ...boxes.flatMap(box =>
      spine.map(([x, y]) =>
        Math.hypot(Math.max(box.left - x, 0, x - box.right), Math.max(box.top - y, 0, y - box.bottom)),
      ),
    ),
  ) - reach;

/** Whether a tool that's already lying there is still out of the way. */
export const isClear = (bit: Bit, blocked: Box[]) => roomAround(bit, blocked) >= 0;

/** How many tools suit a desk of this width. */
export const toolsFor = ({ width, narrow }: Surroundings) => (narrow ? 2 : width < 1000 ? 4 : 5);

/** Adds tools to the ones in `lying` until there are `count`, or no room for more. */
export function layOut(
  order: ToolName[],
  { width, height, narrow, blocked }: Surroundings,
  seed: number,
  count: number,
  lying: Bit[] = [],
): Bit[] {
  const random = seeded(seed ^ (Math.round(width) * 7919));
  const scale = narrow ? 0.66 : width < 1000 ? 0.78 : 0.9;
  const apart = narrow ? 10 : 34;
  const bits = [...lying];

  const spineOf = (x: number, y: number, angle: number, length: number, thickness: number): Point[] => {
    const parts = Math.max(1, Math.ceil(length / Math.max(14, thickness * 0.7)));
    const radians = (angle * Math.PI) / 180;
    const straight = Math.max(0, length - thickness);
    return Array.from({ length: parts + 1 }, (_, i) => {
      const along = (i / parts - 0.5) * straight;
      return [x + Math.cos(radians) * along, y + Math.sin(radians) * along];
    });
  };
  /** How good a spot is, or nothing if it can't lie there. */
  const roomFor = (bit: Bit) => {
    const { spine, reach } = bit;
    const over = spine.filter(([x, y]) => x < 4 || y > height - 4 || x > width - 4);
    if (over.length > spine.length * 0.35) return null;
    const room = roomAround(bit, blocked);
    if (room < 0) return null;
    const toOthers = Math.min(
      ...bits.flatMap(other =>
        other.spine.flatMap(a => spine.map(b => Math.hypot(a[0] - b[0], a[1] - b[1]) - other.reach - reach)),
      ),
    );
    return toOthers < apart ? null : Math.min(room, toOthers, ROOMY);
  };

  for (const tool of order) {
    if (bits.length >= count) break;
    if (bits.some(bit => bit.tool === tool)) continue;
    const art: Tool = TOOLS[tool];
    const length = art.length * scale;
    const thickness = art.thickness * scale;
    // The first ones lie near an edge, where a cat can get at them
    const nearEdge = bits.length < (narrow ? 1 : 2);
    let best: { bit: Bit; score: number } | undefined;
    for (let i = 0; i < TRIES; i++) {
      const edge = random();
      const inset = length * (0.18 + random() * 0.3) + 8;
      const x = !nearEdge || edge < 0.6 ? random() * width : edge < 0.8 ? inset : width - inset;
      const y = nearEdge && edge < 0.6 ? height - inset : 40 + random() * (height - 40);
      const angle = art.reads ? random() * 80 - 40 : random() * 360;
      const spine = spineOf(x, y, angle, length, thickness);
      const bit: Bit = { tool, x, y, angle, scale, spine, reach: thickness / 2 + 3 };
      const room = roomFor(bit);
      if (room === null) continue;
      const score = room + random() * LUCK;
      if (!best || score > best.score) best = { bit, score };
    }
    if (best) bits.push(best.bit);
  }
  return bits;
}
