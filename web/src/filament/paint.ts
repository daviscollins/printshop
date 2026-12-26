import { brightness, isHex } from "../lib/color";
import type { Look } from "../types";

/** For a spool whose color isn't known. */
export const NO_COLOR = "#8a8378";
const HUB = 17;
const RIM = 45; // a spool's radius, empty and full, out of 50

/** How shiny a filament looks when it's wound, and any special finish. Silk catches the light, matte barely does. */
function finish(line: string): { shine: number; className: string } {
  if (/silk|metal/i.test(line)) return { shine: 0.85, className: "" };
  if (/galaxy|sparkle/i.test(line)) return { shine: 0.5, className: "gl" };
  if (/matte|wood|marble/i.test(line)) return { shine: 0.1, className: "" };
  if (/-(CF|GF)/i.test(line)) return { shine: 0.12, className: "fk" };
  if (/petg|translucent/i.test(line)) return { shine: 0.55, className: "" };
  if (/abs|asa|support/i.test(line)) return { shine: 0.28, className: "" };
  return { shine: 0.38, className: "" };
}

/** What the stylesheet needs to draw a filament. `full` is how much of the spool is left, from 0 to 1. */
export function paint({ hex, line, clear }: Partial<Look>, full = 1) {
  // Clear filament is listed as black
  const colors = (hex ?? []).filter(isHex).map(c => (clear && c === "#000000" ? "#E3ECF6" : c));
  const [first = NO_COLOR] = colors;
  const amount = Math.max(0, Math.min(1, full));
  return {
    css: colors.length > 1 ? `linear-gradient(135deg,${colors.join()})` : `linear-gradient(${first},${first})`,
    dark: brightness(first) < 60,
    /** Filament winds onto an area, so the radius grows with its square root. */
    radius: Math.sqrt(HUB ** 2 + (RIM ** 2 - HUB ** 2) * amount),
    ...finish(line ?? ""),
  };
}

/** A flat swatch for a color button. */
export const swatch = (hex: string[]) => (hex.length > 1 ? `linear-gradient(135deg,${hex.join()})` : hex[0]);
