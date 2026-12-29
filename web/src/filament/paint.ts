import { brightness, isHex } from "../lib/color";
import type { Finish, Look } from "../types";

/** For a spool whose color isn't known. */
export const NO_COLOR = "#8a8378";
const HUB = 17;
const RIM = 45; // a spool's radius, empty and full, out of 50

/** The finish a material's name suggests. */
export function finishOf(line: string): Finish {
  if (/\bglow\b/i.test(line)) return "glow";
  if (/metal/i.test(line)) return "metallic";
  if (/silk/i.test(line)) return "silk";
  return /matte|wood|marble/i.test(line) ? "matte" : "regular";
}

export const hasGlitter = (line: string) => /galaxy|sparkle/i.test(line);
export const hasSpecks = (line: string) => /marble/i.test(line);
export const hasFiber = (line: string) => /-(CF|GF)/i.test(line);

const SHINE = { silk: 0.85, metallic: 0.6, matte: 0.1, regular: 0.38, glow: 0.3 };

/** How shiny a filament looks when it's wound. Silk catches the light, matte barely does. */
function shineOf(line: string) {
  const finish = finishOf(line);
  if (finish !== "regular") return SHINE[finish];
  if (hasGlitter(line)) return 0.5;
  if (hasFiber(line)) return 0.12;
  if (/petg|translucent/i.test(line)) return 0.55;
  return /abs|asa|support/i.test(line) ? 0.28 : SHINE.regular;
}

/** Some flecks in a filament, painted as one layer over its color. */
export interface Flecks {
  kind: "glitter" | "specks" | "shimmer" | "fiber";
  colors: string[];
}

function flecksOf(line: string, look: Partial<Look>) {
  const finish = look.finish ?? finishOf(line);
  const layers: Flecks[] = [];
  // Galaxy and Sparkle always glitter, white when no color is set for it
  const glitter = look.glitter?.length ? look.glitter : hasGlitter(line) ? ["#FFFFFF"] : [];
  if (glitter.length) layers.push({ kind: "glitter", colors: glitter });
  if (finish === "metallic") layers.push({ kind: "shimmer", colors: [look.shimmer ?? "#FFFFFF"] });
  if (look.specks?.length) layers.push({ kind: "specks", colors: look.specks });
  if (look.fiber ?? hasFiber(line)) layers.push({ kind: "fiber", colors: ["#FFFFFF"] });
  return layers;
}

/** Bambu's catalog says it in the color code, a dressed spool outright. */
export const isSplit = ({ split, code }: { split?: boolean; code?: string }) => split ?? !!code?.startsWith("T");

/**
 * A color shift on a wound roll, seen from the front. It never splits into halves there: the first color is what you
 * see, and the others come out where the lamp's light falls. `at` goes from 0, the top of the roll, to 1. The band
 * starts at `from`, holds from `lit` to `held` and is gone by `to`.
 */
function shiftStops([base, ...others]: string[], [from, lit, held, to]: number[]) {
  // one other color holds its band; several share it
  const band = others.flatMap((color, i) =>
    others.length > 1
      ? { at: lit + (i * (held - lit)) / (others.length - 1), color }
      : [lit, held].map(at => ({ at, color })),
  );
  return [{ at: 0, color: base }, { at: from, color: base }, ...band, { at: to, color: base }, { at: 1, color: base }];
}

/** The desk's roll is shaded above and below, which takes some of the band. A flat drawing has to leave it out itself. */
const ON_THE_DESK = [0.16, 0.34, 0.48, 0.76];
const DRAWN = [0.24, 0.34, 0.4, 0.56];

/** A stop the way a stylesheet has it. */
const percent = ({ at, color }: { at: number; color: string }) => `${color} ${Math.round(at * 100)}%`;

/** The stops of an SVG gradient down a roll: blending colors, or with `split`, a color shift. */
export function stops(colors: string[], split?: boolean) {
  const n = colors.length;
  if (split && n > 1) return shiftStops(colors, DRAWN);
  return colors.map((color, i) => ({ at: n > 1 ? i / (n - 1) : 0, color }));
}

const parts = (colors: string[]) =>
  colors.map(
    (c, i) => `${c} ${+((i / colors.length) * 100).toFixed(2)}% ${+(((i + 1) / colors.length) * 100).toFixed(2)}%`,
  );

/** A filament seen from the side, or along a bar. Side by side colors lie one above the other. */
export function fill(colors: string[], split?: boolean) {
  if (colors.length < 2) return colors[0];
  return split ? `linear-gradient(180deg,${parts(colors)})` : `linear-gradient(135deg,${colors})`;
}

/** The same color shift for the stylesheet. */
export const shifting = (colors: string[]) => `linear-gradient(180deg,${shiftStops(colors, ON_THE_DESK).map(percent)})`;

/**
 * The stops of a gradient down a spool seen face on, the way it comes out in a print. The first and last color start
 * inside the rim, so they show as much as the others.
 */
export const downward = (colors: string[]) =>
  colors.map((color, i) => ({ at: 0.12 + (i * 0.76) / (colors.length - 1), color }));

/** How far the light turns the color of a spool seen face on, either side of a glint, in parts of a circle. */
const [HELD, GONE] = [0.05, 0.15];

/**
 * A color shift on a spool seen face on: the other colors, clear between the two glints. It goes over the first color
 * and turns with the light, so it starts a quarter before the sheen.
 */
export function turning([, ...others]: string[]) {
  const part = (at: number) => `${+(at * 100).toFixed(2)}%`;
  const across = others.length > 1 ? others : [others[0], others[0]];
  const glint = (at: number) => [
    `${across[0]}00 ${part(at - GONE)}`,
    ...across.map((color, i) => `${color} ${part(at - HELD + (i * 2 * HELD) / (across.length - 1))}`),
    `${across.at(-1)}00 ${part(at + GONE)}`,
  ];
  return `conic-gradient(from calc(var(--sheen) - 90deg),${[...glint(0.25), ...glint(0.75)]})`;
}

/** A round swatch. Side by side colors share the circle, the first on the left. */
export function disc(colors: string[], split?: boolean) {
  return split && colors.length > 1 ? `conic-gradient(from 180deg,${parts(colors)})` : fill(colors);
}

/** What the stylesheet needs to draw a filament. `full` is how much of the spool is left, from 0 to 1. */
export function paint({ hex, line, clear, ...look }: Partial<Look> & { code?: string }, full = 1) {
  // Clear filament is listed as black
  const colors = (hex ?? []).filter(isHex).map(c => (clear && c === "#000000" ? "#E3ECF6" : c));
  const [first = NO_COLOR] = colors;
  const amount = Math.max(0, Math.min(1, full));
  const split = colors.length > 1 && isSplit(look);
  const blends = colors.length > 1 && !split;
  const shine = look.finish ? SHINE[look.finish] : shineOf(line ?? "");
  // A background's last layer has to be an image, so one color is a gradient too
  const one = `linear-gradient(${first},${first})`;
  return {
    css: colors.length > 1 ? disc(colors, split) : one,
    side: colors.length > 1 ? fill(colors, split) : one,
    split,
    /** As `side`, on a roll in the AMS. */
    wound: split ? shifting(colors) : colors.length > 1 ? fill(colors) : one,
    /** On a spool seen face on, with what goes over it where the light falls, if it's a color shift. */
    face: blends ? `linear-gradient(180deg,${downward(colors).map(percent)})` : one,
    turn: split ? turning(colors) : undefined,
    /** How shiny that is. White light across a gradient hides its colors, so it gets less. */
    glare: blends ? shine * 0.53 : shine,
    /** The color it glows in, if it glows in the dark. */
    glow: (look.finish ?? finishOf(line ?? "")) === "glow" ? first : undefined,
    flecks: flecksOf(line ?? "", look),
    dark: brightness(first) < 60,
    /** Filament winds onto an area, so the radius grows with its square root. */
    radius: Math.sqrt(HUB ** 2 + (RIM ** 2 - HUB ** 2) * amount),
    shine,
  };
}

/** A flat swatch for a color button. */
export const swatch = (look: { hex: string[]; split?: boolean; code?: string }) => disc(look.hex, isSplit(look));
