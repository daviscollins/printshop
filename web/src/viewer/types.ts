export type Vec3 = [number, number, number];

/** Everything on one plate. */
export interface Mesh {
  /** What Bambu Studio counts it as, from 1. Empty plates are left out, so it isn't always its place in the list. */
  number: number;
  /** What it was called in Bambu Studio, or "". */
  name: string;
  /** x, y, z and the filament slot of each corner. */
  vertices: Float32Array<ArrayBuffer>;
  triangles: Uint32Array<ArrayBuffer>;
  /** The filament slots it uses, counted from 0. */
  slots: number[];
  /** The same for two meshes with the same shape. */
  checksum: number;
  /** In millimeters. */
  size: Vec3;
}

/** What's in a model file. */
export interface ModelInfo {
  plates: Mesh[];
  /** By filament slot. */
  colors: string[];
  names: string[];
  layerHeight: number;
  walls: number;
  /** From 0 to 1. */
  infill: number;
  pattern: string;
  vase: boolean;
}

export interface ReadRequest {
  id: number;
  buffer: ArrayBuffer;
  ext: string;
}

export type ReadResult = { id: number; model: ModelInfo } | { id: number; error: string };
