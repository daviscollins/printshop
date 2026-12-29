export const clamp = (value: number, min: number, max: number) => Math.max(min, Math.min(max, value));
export const between = (min: number, max: number) => min + Math.random() * (max - min);
export const coin = () => Math.random() < 0.5;
/** A number that's up to `share` more or less. */
export const about = (value: number, share = 0.25) => value * (1 + (Math.random() - 0.5) * 2 * share);

/** Random numbers that come out the same for the same seed (mulberry32). */
export function seeded(seed: number) {
  let a = seed;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 2 ** 32;
  };
}

/**
 * Scatters dots over a square that repeats, none too close to another: at least `apart` times their two sizes. Leaves
 * out what doesn't fit. `taken` are dots that are there already.
 */
export function scatter(
  sizes: number[],
  side: number,
  apart: number,
  taken: { x: number; y: number; size: number }[] = [],
  random = Math.random,
) {
  const dots: typeof taken = [];
  const across = (a: number, b: number) => Math.min(Math.abs(a - b), side - Math.abs(a - b));
  for (const size of sizes)
    for (let tries = 0; tries < 60; tries++) {
      const [x, y] = [random() * side, random() * side];
      const isFree = (dot: (typeof taken)[number]) =>
        Math.hypot(across(x, dot.x), across(y, dot.y)) >= apart * (size + dot.size);
      if (![...taken, ...dots].every(isFree)) continue;
      dots.push({ x, y, size });
      break;
    }
  return dots;
}

/** Smooth random hills between the heights that `at` gives for each point of a grid. */
export function smoothNoise(at: (column: number, row: number) => number) {
  const ease = (t: number) => t * t * (3 - 2 * t);
  return (x: number, y: number) => {
    const column = Math.floor(x);
    const row = Math.floor(y);
    const u = ease(x - column);
    const v = ease(y - row);
    const top = at(column, row) * (1 - u) + at(column + 1, row) * u;
    const bottom = at(column, row + 1) * (1 - u) + at(column + 1, row + 1) * u;
    return top * (1 - v) + bottom * v;
  };
}
