// Which spool stands where. The wall is rows of equal spots, and a shelf takes as many of them as it has spools.
import type { Spool } from "../types";

export interface Group {
  name: string;
  spools: Spool[];
  left: number;
}
/** The part of a shelf that stands on one row. `at` is its first spot. */
export interface Run {
  group: Group;
  spools: Spool[];
  at: number;
  /** The shelf's name goes over its first part. */
  first: boolean;
}

const parts = (group: Group, cols: number): Run[] =>
  Array.from({ length: Math.ceil(group.spools.length / cols) }, (_, i) => ({
    group,
    spools: group.spools.slice(i * cols, (i + 1) * cols),
    at: 0,
    first: i === 0,
  }));

/** The shelves from A to Z, each on the next row if this one hasn't room for it. */
export function inOrder(groups: Group[], cols: number): Run[][] {
  const rows: Run[][] = [];
  let at = cols;
  for (const run of groups.flatMap(g => parts(g, cols))) {
    if (at + run.spools.length > cols) {
      rows.push([]);
      at = 0;
    }
    rows.at(-1)!.push({ ...run, at });
    at += run.spools.length;
  }
  return rows;
}

/** The shelves that together come closest to filling `room` spots, the earliest in the alphabet first. */
function filling(groups: Group[], room: number) {
  const found: (Group[] | undefined)[] = [[]];
  for (const group of groups)
    for (let n = room - group.spools.length; n >= 0; n--)
      if (found[n]) found[n + group.spools.length] ??= [...found[n]!, group];
  return found.findLast(Boolean)!;
}

/** Each row starts with the next shelf in the alphabet and is filled up with whichever others fit. */
function packed(groups: Group[], cols: number): Run[][] {
  const rows: Run[][] = [];
  let left = [...groups];
  while (left.length) {
    const own = parts(left.shift()!, cols);
    rows.push(...own.map(run => [run]));
    const row = rows.at(-1)!;
    let at = own.at(-1)!.spools.length;
    const others = filling(left, cols - at);
    for (const group of others) {
      row.push({ group, spools: group.spools, at, first: true });
      at += group.spools.length;
    }
    left = left.filter(g => !others.includes(g));
  }
  return rows;
}

/** Spots left empty before the last row. */
const gaps = (rows: Run[][], cols: number) =>
  rows.slice(0, -1).reduce((n, row) => n + cols - row.reduce((used, run) => used + run.spools.length, 0), 0);

/** The order that fills the rows best, or A to Z where that's no worse. */
export function bestFit(groups: Group[], cols: number): Run[][] {
  const [best, plain] = [packed(groups, cols), inOrder(groups, cols)];
  const better = best.length - plain.length || gaps(best, cols) - gaps(plain, cols);
  return better < 0 ? best : plain;
}

/** All spools on one shelf that goes on from row to row. */
export const oneShelf = (spools: Spool[], cols: number): Spool[][] =>
  Array.from({ length: Math.ceil(spools.length / cols) }, (_, i) => spools.slice(i * cols, (i + 1) * cols));

/** How many spots a wall that wide has. Fewer than three would leave a phone nearly empty. */
export const spotsIn = (width: number) => Math.max(3, Math.floor(width / 124));
