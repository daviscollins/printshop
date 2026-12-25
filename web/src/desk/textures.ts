// Small tiling textures for the stylesheet, painted once: the wall's plaster, kraft paper and glitter.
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

const glitter = (size: number) =>
  tile(size, pixels => {
    for (let i = 0; i < 230; i++) gray(pixels, Math.floor(Math.random() * size * size), 255, 90 + Math.random() * 165);
  });

export function paintTextures() {
  const { style } = document.documentElement;
  style.setProperty("--plaster", plaster(256));
  style.setProperty("--kraft", kraft(96));
  style.setProperty("--glitter", glitter(120));
}
