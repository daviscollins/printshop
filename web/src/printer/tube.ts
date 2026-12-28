// Where the PTFE tube from the slot in use goes: off the desk to the printer, which isn't drawn. Tubes work worse the
// longer they are, so it takes the nearer side, in one wide bend.

export interface TubeRoute {
  /** Where it leaves the AMS, and whether it goes down from there or, on an AMS lite, up. */
  x: number;
  y: number;
  up: boolean;
  /** The desk's sides. */
  left: number;
  right: number;
  /** The unit's own sides, for a slot in a row with another in front of it: its tube comes out beside the row. */
  beside?: { left: number; right: number };
  /** What it keeps above: the print's label, or a unit standing below. */
  others: { left: number; right: number; top: number }[];
}

const WALL = 5; // half its width
const DEEPEST = 120;

export function tubePath({ x, y, up, left, right, beside, others }: TubeRoute) {
  const end = x - left < right - x ? left - 8 : right + 8;
  const n = (value: number) => +value.toFixed(1);
  if (beside) {
    const start = end < x ? beside.left + 14 : beside.right - 14; // hidden behind the unit
    const across = end - start;
    return `M${n(start)} ${n(y)}C${n(start + across * 0.5)} ${n(y)} ${n(start + across * 0.6)} ${n(y + 7)} ${n(end)} ${n(y + 7)}`;
  }
  const across = end - x;
  const from = Math.min(x, end);
  const to = Math.max(x, end);
  let depth = up ? 24 : Math.min(DEEPEST, Math.max(44, Math.abs(across) * 0.3));
  if (!up)
    for (const other of others) {
      const room = other.top - y;
      if (room > 0 && other.left < to && other.right > from) depth = Math.min(depth, room - WALL - 6);
    }
  depth = Math.max(13, depth) * (up ? -1 : 1);
  const start = up ? y + 4 : y - 14; // hidden behind the unit
  return `M${n(x)} ${n(start)}C${n(x)} ${n(y + depth * 0.62)} ${n(x + across * 0.3)} ${n(y + depth)} ${n(end)} ${n(y + depth)}`;
}
