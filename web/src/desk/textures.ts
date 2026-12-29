// Small tiling textures for the stylesheet, painted once: the wall's plaster, kraft paper, and the flecks in filament.
import type { Flecks } from "../filament/paint";
import { rgb } from "../lib/color";
import { smoothNoise } from "../lib/math";

/** Paints one tile as a CSS image. `paint` fills in red, green, blue and opacity for every pixel. */
function tile(size: number, paint: (pixels: Uint8ClampedArray) => void) {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = size;
  const context = canvas.getContext("2d")!;
  const image = context.createImageData(size, size);
  paint(image.data);
  context.putImageData(image, 0, 0);
  return `url(${canvas.toDataURL()})`;
}

function gray(pixels: Uint8ClampedArray, pixel: number, brightness: number, opacity: number) {
  pixels.fill(brightness, pixel * 4, pixel * 4 + 3);
  pixels[pixel * 4 + 3] = opacity;
}

/** Noise that lines up with itself at the edges of the tile. */
function tilingNoise(size: number, cells: number) {
  const heights = Array.from({ length: cells * cells }, Math.random);
  const noise = smoothNoise((column, row) => heights[(row % cells) * cells + (column % cells)]);
  return (x: number, y: number) => noise(((x % size) / size) * cells, ((y % size) / size) * cells);
}

function plaster(size: number) {
  const fine = tilingNoise(size, 85);
  const coarse = tilingNoise(size, 37);
  const height = (x: number, y: number) => fine(x, y) * 0.55 + coarse(x, y) * 0.45;
  return tile(size, pixels => {
    for (let y = 0; y < size; y++)
      for (let x = 0; x < size; x++) {
        gray(pixels, y * size + x, 128 + (height(x, y) - height(x + 1, y + 1.5)) * 70, 105); // lit from the top left
      }
  });
}

const kraft = (size: number) =>
  tile(size, pixels => {
    for (let i = 0; i < size * size; i++) gray(pixels, i, Math.random() < 0.5 ? 0 : 255, Math.random() * 17);
  });

const SIZE = 120;
/** How many flecks of each kind a tile has, how big they are, and how solid at least and at most. */
const FLECKS = {
  glitter: { count: 230, radius: 0.9, from: 0.55, to: 1 },
  shimmer: { count: 1700, radius: 0.45, from: 0.25, to: 0.7 },
  specks: { count: 110, radius: 1.5, from: 0.65, to: 0.95 },
  fiber: { count: 230, radius: 0.55, from: 0.1, to: 0.3 },
};
const painted = new Map<string, string>();

/** A tile of flecks as a CSS image, painted the first time it's asked for. */
export function fleckTile({ kind, colors }: Flecks) {
  const key = kind + colors.join();
  let image = painted.get(key);
  if (image) return image;
  const { count, radius, from, to } = FLECKS[kind];
  // Twice the size it's shown at, so they stay sharp on a dense screen
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = SIZE * 2;
  const context = canvas.getContext("2d")!;
  context.scale(2, 2);
  for (let i = 0; i < count; i++) {
    const [r, g, b] = rgb(colors[i % colors.length]);
    context.fillStyle = `rgb(${r} ${g} ${b} / ${from + Math.random() * (to - from)})`;
    context.beginPath();
    const [x, y] = [Math.random() * SIZE, Math.random() * SIZE];
    const size = radius * (0.6 + Math.random() * 0.8);
    // Specks are uneven chips, the rest are round
    if (kind === "specks") context.ellipse(x, y, size * 1.4, size * 0.7, Math.random() * Math.PI, 0, Math.PI * 2);
    else context.arc(x, y, size, 0, Math.PI * 2);
    context.fill();
  }
  image = `url(${canvas.toDataURL()})`;
  painted.set(key, image);
  return image;
}

/** The layers for a spool's `--flecks`. */
export const fleckLayers = (flecks: Flecks[]) => flecks.map(fleckTile).join() || undefined;

export function paintTextures() {
  const { style } = document.documentElement;
  style.setProperty("--plaster", plaster(256));
  style.setProperty("--kraft", kraft(96));
}
