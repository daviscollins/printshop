export const isHex = (color: string) => /^#[0-9A-F]{6}$/i.test(color);

export function rgb(hex: string): [number, number, number] {
  const n = parseInt(hex.slice(1, 7), 16);
  return [n >> 16, (n >> 8) & 255, n & 255];
}

/** How bright a color looks, from 0 to 255. */
export function brightness(hex: string) {
  const [r, g, b] = rgb(hex);
  return r * 0.3 + g * 0.59 + b * 0.11;
}

export function saturation(hex: string) {
  const channels = rgb(hex);
  return Math.max(...channels) - Math.min(...channels);
}
