// Small tiling textures for the stylesheet, painted once: the wall's plaster, kraft paper, and the flecks in filament.
import type { Flecks } from "../filament/paint";
import { rgb } from "../lib/color";
import { between, scatter, smoothNoise } from "../lib/math";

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
interface Grain {
  count: number;
  /** The smallest and the biggest. Most are nearer the smallest. */
  size: [number, number];
  /** How solid they are, at least and at most. */
  solid: [number, number];
  /** How far from each other, in their own sizes. 0 is anywhere: there are too many for a clump to show. */
  apart: number;
  /** How many of them take the first color, from 0 to 1. The colors take turns without it. */
  first?: number;
  /** They face the lamp: nearly white in the middle, with four short rays. */
  glint?: boolean;
}
/** The flecks of each kind on a tile. Glitter has a few glints, more flecks and a fine dust between them. Marble has a few big grains, more small ones, and dust. */
const FLECKS: Record<Flecks["kind"], Grain[]> = {
  glitter: [
    { count: 30, size: [0.8, 1.15], solid: [0.95, 1], apart: 4.5, glint: true },
    { count: 160, size: [0.45, 0.95], solid: [0.75, 1], apart: 2.4 },
    { count: 280, size: [0.2, 0.4], solid: [0.5, 0.95], apart: 1.6 },
  ],
  shimmer: [{ count: 2200, size: [0.22, 0.5], solid: [0.25, 0.7], apart: 0 }],
  specks: [
    { count: 55, size: [1, 1.48], solid: [0.65, 0.95], apart: 2.6, first: 0.8 },
    { count: 230, size: [0.44, 0.94], solid: [0.45, 0.9], apart: 2.2, first: 0.7 },
    { count: 450, size: [0.2, 0.35], solid: [0.25, 0.5], apart: 1.5, first: 0.5 },
  ],
  fiber: [{ count: 230, size: [0.33, 0.77], solid: [0.1, 0.3], apart: 2 }],
};
const painted = new Map<string, string>();

/** The corners of an uneven grain of stone around 0, 0. */
function chip(size: number) {
  const corners = 5 + Math.floor(Math.random() * 3);
  const turn = Math.random() * Math.PI * 2;
  const long = between(0.75, 1.35);
  return Array.from({ length: corners }, (_, i) => {
    const angle = ((i + between(-0.35, 0.35)) / corners) * Math.PI * 2;
    const far = size * between(0.75, 1.25);
    const [x, y] = [Math.cos(angle) * far * long, (Math.sin(angle) * far) / long];
    return [x * Math.cos(turn) - y * Math.sin(turn), x * Math.sin(turn) + y * Math.cos(turn)];
  });
}

/** Four thin rays and a bright middle, in the color `context` has. */
function drawGlint(context: CanvasRenderingContext2D, x: number, y: number, size: number, core: string) {
  const [ray, waist] = [size * 3, size * 0.32];
  context.beginPath();
  for (let i = 0; i < 8; i++) {
    const far = i % 2 ? waist : ray;
    context.lineTo(x + Math.cos((i * Math.PI) / 4) * far, y + Math.sin((i * Math.PI) / 4) * far);
  }
  context.fill();
  context.beginPath();
  context.arc(x, y, size, 0, Math.PI * 2);
  context.fill();
  context.fillStyle = core;
  context.beginPath();
  context.arc(x, y, size * 0.68, 0, Math.PI * 2);
  context.fill();
}

/** A tile of flecks as a CSS image, painted the first time it's asked for. */
export function fleckTile({ kind, colors }: Flecks) {
  const key = kind + colors.join();
  let image = painted.get(key);
  if (image) return image;
  // Twice the size it's shown at, so they stay sharp on a dense screen
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = SIZE * 2;
  const context = canvas.getContext("2d")!;
  context.scale(2, 2);
  const there: ReturnType<typeof scatter> = [];
  for (const { count, size, solid, apart, first, glint } of FLECKS[kind]) {
    const sizes = Array.from({ length: count }, () => size[0] + Math.random() ** 1.5 * (size[1] - size[0]));
    const dots = apart
      ? scatter(sizes, SIZE, apart, there)
      : sizes.map(size => ({ x: Math.random() * SIZE, y: Math.random() * SIZE, size }));
    there.push(...dots);
    dots.forEach((dot, i) => {
      // The first color more often, or else each in turn
      const other = 1 + (i % Math.max(1, colors.length - 1));
      const [r, g, b] = rgb(colors[(first === undefined ? i : Math.random() < first ? 0 : other) % colors.length]);
      const color = `rgb(${r} ${g} ${b} / ${between(...solid)})`;
      const core = `rgb(${[r, g, b].map(c => Math.round(c + (255 - c) * 0.75)).join(" ")})`;
      const corners = kind === "specks" ? chip(dot.size) : null;
      // One over the edge goes on at the other side
      for (const x of [dot.x - SIZE, dot.x, dot.x + SIZE])
        for (const y of [dot.y - SIZE, dot.y, dot.y + SIZE]) {
          if (Math.min(x, y) < -4 || Math.max(x, y) > SIZE + 4) continue;
          context.fillStyle = color;
          if (glint) {
            drawGlint(context, x, y, dot.size, core);
            continue;
          }
          context.beginPath();
          if (corners) for (const [dx, dy] of corners) context.lineTo(x + dx, y + dy);
          else context.arc(x, y, dot.size, 0, Math.PI * 2);
          context.fill();
        }
    });
  }
  // Says that it's twice the size, or the AMS would show it that big
  image = `image-set(url(${canvas.toDataURL()}) 2x)`;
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
