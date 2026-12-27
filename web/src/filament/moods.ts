// How a spool that's nearly gone feels about it. Whether it's low at all is judged by the spool itself here, unlike
// "running low", which counts every spool of a color.
import type { Spool } from "../types";

/** "shaky" while it's printed from, "scared" while it isn't, and "super" once it prints on with nothing left. */
export type Mood = "" | "shaky" | "scared" | "super";

/** `edge` is the weight from the settings. At 0 no spool has a mood. */
export function moodOf(s: Spool, edge: number): Mood {
  if (s.state !== "open" || s.empty || !(edge > 0) || s.left > edge) return "";
  if (s.in_print) return s.left > 0 ? "shaky" : "super";
  return s.left > 0 ? "scared" : "";
}

/** It ran out or reads 0 g, and the print that used it is over, so the owner can be asked about it. */
export const readsEmpty = (s: Spool) => s.state === "open" && !s.in_print && (s.left <= 0 || !!s.empty);

// ── The shiver ──

const NOTICES = 230; // px at which a scared spool first notices the mouse
const TOUCHING = 30;
/** Seconds a shiver lasts, and from the start of one to the next. */
export const SHIVER = { lasts: 1.3, every: 2.8 };
const CALM = 0.6; // how strong a shiver is, where 1 is a spool scared stiff

/** From 0, too far off to notice, to 1. */
export const fearAt = (distance: number) =>
  Math.max(0, 1 - Math.max(0, distance - TOUCHING) / (NOTICES - TOUCHING)) ** 1.4;

/** How hard a spool shivers by itself: it swells quickly, dies away, then rests. */
export function shiverAt(seconds: number) {
  const part = (seconds % SHIVER.every) / SHIVER.lasts;
  return part < 1 ? CALM * Math.sin(Math.PI * part ** 0.6) ** 2 : 0;
}
