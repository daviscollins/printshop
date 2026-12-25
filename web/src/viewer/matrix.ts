// Vectors and 4×4 matrices, stored column by column like WebGPU wants them.
import type { Vec3 } from "./types";

export const dot = (a: Vec3, b: Vec3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const cross = (a: Vec3, b: Vec3): Vec3 => [
  a[1] * b[2] - a[2] * b[1],
  a[2] * b[0] - a[0] * b[2],
  a[0] * b[1] - a[1] * b[0],
];
export const along = (from: Vec3, direction: Vec3, distance: number): Vec3 => [
  from[0] + direction[0] * distance,
  from[1] + direction[1] * distance,
  from[2] + direction[2] * distance,
];
export function normalize(a: Vec3): Vec3 {
  const length = Math.hypot(...a) || 1;
  return [a[0] / length, a[1] / length, a[2] / length];
}

export function multiply(a: ArrayLike<number>, b: ArrayLike<number>) {
  const out = new Float32Array(16);
  for (let col = 0; col < 4; col++)
    for (let row = 0; row < 4; row++) {
      for (let k = 0; k < 4; k++) out[col * 4 + row] += a[k * 4 + row] * b[col * 4 + k];
    }
  return out;
}

export function lookAt(eye: Vec3, target: Vec3) {
  const z = normalize([eye[0] - target[0], eye[1] - target[1], eye[2] - target[2]]);
  const x = normalize(cross(Math.abs(z[2]) > 0.999 ? [0, 1, 0] : [0, 0, 1], z));
  const y = cross(z, x);
  return [x[0], y[0], z[0], 0, x[1], y[1], z[1], 0, x[2], y[2], z[2], 0, -dot(x, eye), -dot(y, eye), -dot(z, eye), 1];
}

/** `shift` moves the picture by less than a pixel, for smoother edges once many are averaged. */
export function perspective(fov: number, aspect: number, near: number, far: number, shift: [number, number]) {
  const scale = 1 / Math.tan(fov / 2);
  return [
    scale / aspect,
    0,
    0,
    0,
    0,
    scale,
    0,
    0,
    shift[0],
    shift[1],
    far / (near - far),
    -1,
    0,
    0,
    (near * far) / (near - far),
    0,
  ];
}

/** The view from a light far away, wide enough for everything within `radius` of the center. */
export function lightView(direction: Vec3, center: Vec3, radius: number) {
  const flat = [1 / radius, 0, 0, 0, 0, 1 / radius, 0, 0, 0, 0, -1 / (radius * 6), 0, 0, 0, 0, 1];
  return multiply(flat, lookAt(along(center, direction, radius * 3), center));
}

/** Evenly spread numbers from 0 to 1 that never repeat (a Halton sequence). */
export function halton(index: number, base: number) {
  let fraction = 1;
  let result = 0;
  for (let i = index; i; i = Math.floor(i / base)) {
    fraction /= base;
    result += fraction * (i % base);
  }
  return result;
}
