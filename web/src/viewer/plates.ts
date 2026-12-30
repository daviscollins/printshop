// Which plate of a file is being printed.
import type { Job } from "../types";
import type { Mesh } from "./types";

/**
 * Where the plate that's printing is in the list, or the first one if that can't be told. Without a number from the
 * printer it goes by the print's name: Bambu Studio ends it with the plate's name, or "_plate_2" if it has none.
 */
export function plateOf(job: Job | null | undefined, plates: Pick<Mesh, "number" | "name">[]): number {
  if (!job || plates.length < 2) return 0;
  const number = job.plate || Number(/_plate_(\d+)$/.exec(job.name)?.[1]);
  const numbered = plates.findIndex(p => p.number === number);
  if (numbered >= 0) return numbered;

  const named = plates.filter(p => p.name && job.name.endsWith("_" + p.name));
  const longest = Math.max(...named.map(p => p.name.length));
  const best = named.filter(p => p.name.length === longest);
  return best.length === 1 ? plates.indexOf(best[0]) : 0; // several plates can have the same name
}
