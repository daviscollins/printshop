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
