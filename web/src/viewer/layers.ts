// Between layers and heights.
import type { Job } from "../types";

/** A sliver at the top still counts as a layer. */
export const layersIn = (height: number, layerHeight: number) => Math.max(1, Math.ceil(height / layerHeight - 0.02));

/** Where to cut a model to show it up to a layer: through the middle, never exactly along a flat face. */
export const cutAt = (layer: number, layers: number, layerHeight: number) =>
  layer >= layers ? 1e9 : (layer - 0.4) * layerHeight;

/** How far a print is, counted in the model's own layers. Only sure when the printer says which layer it's on. */
export function printedLayers(job: Job, height: number, layerHeight: number): { layer: number; sure: boolean } {
  const layers = layersIn(height, layerHeight);
  return job.layers > 1
    ? { layer: Math.max(1, Math.min(layers, Math.round((job.layer * layers) / job.layers))), sure: true }
    : { layer: Math.max(1, Math.round((layers * (job.pct || 0)) / 100)), sure: false };
}
