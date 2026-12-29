// Asking for a new printer's hours at the end of setup: when, and what to say about them
import type { Cloud, PrinterDesk } from "../types";

/** Only for one that was added, so it had no model `before`, and that didn't bring back hours from an earlier time. */
export const asksHours = (before: string, desk: PrinterDesk | undefined) =>
  !before && !!desk?.care && !desk.care.reading;

export function foundSoFar(desk: PrinterDesk | undefined, cloud: Cloud | undefined) {
  if (cloud?.reading) return "Optional. Your past prints are still coming in.";
  const hours = Math.round(desk?.care?.known ?? 0);
  if (!hours) return "Optional. For the hour meter.";
  return `Optional. printshop already found ${hours.toLocaleString()} hours.`;
}
