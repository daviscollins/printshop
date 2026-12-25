// The cutting mat: where it lies, and what's printed on it.
import { isNarrow } from "./lamp.svelte";

export interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** `top` is the part of the desk that's under the phone's status bar. */
export function matOn(width: number, height: number, top: number): Rect {
  const narrow = isNarrow(width);
  const side = narrow ? 9 : Math.max(18, ((width - 1330) / 2) * 0.55);
  return { x: side, y: top + (narrow ? 34 : 38), width: width - side * 2, height: height - top - (narrow ? 50 : 62) };
}

/** White on black: the inch grid, rulers and angle lines. `titleBottom` keeps the top margin free for the name. */
export function printMat(
  canvas: HTMLCanvasElement,
  width: number,
  height: number,
  density: number,
  mat: Rect,
  titleBottom: number,
) {
  canvas.width = width * density;
  canvas.height = height * density;
  const context = canvas.getContext("2d")!;
  context.scale(density, density);
  context.fillStyle = "#000";
  context.fillRect(0, 0, width, height);

  const narrow = isNarrow(width);
  const margin = narrow ? 16 : 30;
  const inner = mat.width - margin * 2;
  const columns = Math.max(5, Math.round(inner / (narrow ? 48 : 58)));
  const inch = inner / columns;
  const left = mat.x + margin;
  const right = left + inner;
  const bottom = mat.y + mat.height - margin;
  const rows = Math.max(1, Math.floor((bottom - titleBottom - (narrow ? 8 : 15)) / inch));
  const top = bottom - rows * inch;

  const line = (x1: number, y1: number, x2: number, y2: number, opacity: number, thickness = 1) => {
    context.strokeStyle = `rgba(255,255,255,${opacity})`;
    context.lineWidth = thickness;
    context.beginPath();
    context.moveTo(x1, y1);
    context.lineTo(x2, y2);
    context.stroke();
  };

  // Every half inch
  for (let i = 0; i <= columns * 2; i++)
    line(left + (i * inch) / 2, top, left + (i * inch) / 2, bottom, i % 2 ? 0.13 : 0.36);
  for (let i = 0; i <= rows * 2; i++)
    line(left, bottom - (i * inch) / 2, right, bottom - (i * inch) / 2, i % 2 ? 0.13 : 0.36);

  // 45 and 60 degrees
  const tall = bottom - top;
  context.save();
  context.beginPath();
  context.rect(left, top, inner, tall);
  context.clip();
  line(left, bottom, left + tall, top, 0.4);
  line(left, bottom, left + tall / Math.tan(Math.PI / 3), top, 0.4);
  line(right, bottom, right - tall, top, 0.4);
  context.restore();

  for (const y of [top, bottom]) line(left, y, right, y, 0.75, 1.4);
  for (const x of [left, right]) line(x, top, x, bottom, 0.75, 1.4);
  if (narrow) return;

  // Rulers in eighths, longer at the quarters, halves and inches
  const tick = (i: number) => (i % 2 ? 4 : i % 4 ? 6 : i % 8 ? 9 : 12);
  for (let i = 0; i <= columns * 8; i++) {
    const x = left + (i * inch) / 8;
    line(x, bottom, x, bottom + tick(i), 0.7);
    line(x, top, x, top - tick(i), 0.7);
  }
  for (let i = 0; i <= rows * 8; i++) {
    const y = bottom - (i * inch) / 8;
    line(left, y, left - tick(i), y, 0.7);
    line(right, y, right + tick(i), y, 0.7);
  }
  context.fillStyle = "rgba(255,255,255,.8)";
  context.font = `600 11px ${getComputedStyle(document.documentElement).getPropertyValue("--din")}`;
  context.textAlign = "center";
  for (let i = 1; i < columns; i++) context.fillText(String(i), left + i * inch, bottom + 23);
  for (let i = 1; i < rows; i++) context.fillText(String(i), left - 20, bottom - i * inch + 4);
}
