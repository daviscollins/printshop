// Print progress in words.
import { doneAt, listed, minutes } from "../lib/format";
import type { Job } from "../types";

/** "57 min left, done at 12:26 PM". */
export function progressOf(job: Job) {
  if (job.preparing) return "Getting ready";
  const left = job.mins && minutes(job.mins) + " left";
  return listed(job.paused && "Paused", left, left && !job.paused && "done " + doneAt(job.mins!)) || "Printing";
}

/** The browser tab's title. `ended` is for a print that ended while nobody was looking. */
export function titleOf(job: Job | null | undefined, ended: boolean) {
  if (job) return `${job.paused ? "Paused, " : ""}${Math.round(job.pct)}% – printshop`;
  return ended ? "Print ended – printshop" : "printshop";
}
