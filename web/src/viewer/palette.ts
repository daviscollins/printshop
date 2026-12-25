// Filament colors, the way the shader wants them.
import { isHex, rgb } from "../lib/color";
import type { FileFilament, Look, ProjectFile } from "../types";
import type { ModelInfo, Vec3 } from "./types";

const MAX_SLOTS = 16;
const FALLBACK = "#8a8f96";

const toLinear = (channel: number) => (channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4);
const linear = (hex: string): Vec3 => {
  const [r, g, b] = rgb(isHex(hex.slice(0, 7)) ? hex : "#808080");
  return [toLinear(r / 255), toLinear(g / 255), toLinear(b / 255)];
};
/** Real plastic is never fully black or white. */
const plastic = (color: Vec3) => color.map(c => 0.012 + c * 0.76);

/** The numbers of the materials in the shader. */
function materialOf({ line, clear }: Look) {
  if (/silk/i.test(line)) return 1;
  if (/\bCF\b|carbon/i.test(line)) return 2;
  if (clear || /transl|clear/i.test(line)) return 3;
  if (/matte/i.test(line)) return 4;
  if (/metal|galaxy|sparkle|glitter/i.test(line)) return 5;
  return 0;
}

/** 16 colors with their material, then 16 second colors with how they blend: 0 none, 1 two colors, 2 more. */
export function paletteOf(looks: Look[]) {
  const palette = new Float32Array(MAX_SLOTS * 8);
  for (let slot = 0; slot < MAX_SLOTS; slot++) {
    const look = looks[slot] ?? looks[0] ?? { hex: [], line: "" };
    const [first = FALLBACK, second] = look.hex;
    const material = materialOf(look);
    let color = linear(first);
    if (material === 3 && Math.max(...color) < 0.02) color = [0.62, 0.66, 0.68]; // clear filament is listed as black
    palette.set([...plastic(color), material], slot * 4);
    if (second) palette.set([...plastic(linear(second)), look.hex.length > 2 ? 2 : 1], (MAX_SLOTS + slot) * 4);
  }
  return palette;
}

/** What a file is meant to be printed in, by slot. Uses the exact color of the matching spool if there is one. */
export function fileLooks(file: ProjectFile, info: ModelInfo): Look[] {
  const filaments = file.filaments;
  return Array.from({ length: Math.max(info.colors.length, 1) }, (_, slot) => {
    const raw = info.colors[slot] || filaments[0]?.hex || FALLBACK; // #RRGGBBAA when it's clear
    const hex = raw.slice(0, 7).toUpperCase();
    const sameColor = (f: FileFilament) => f.hex === hex;
    const named = (info.names[slot] ?? "").replace(/^Bambu\s+/, "").replace(/\s*@.*$/, "");
    const line = named || filaments.find(sameColor)?.line || "";
    const own = filaments.find(f => sameColor(f) && line.includes(f.line));
    return {
      hex: own?.have?.hex?.length ? own.have.hex : [hex],
      line,
      clear: (raw.length === 9 && !/ff$/i.test(raw)) || !!own?.clear,
    };
  });
}
