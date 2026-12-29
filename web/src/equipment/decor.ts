// What's on a printer's desk just for looks. Each desk has its own, so it's clear at a glance which one it is.

export type Picture = "ari" | "wyatt";
export type Ornament = "plant" | "mug" | "cactus" | "duck";
export interface Decor {
  /** On the wall. */
  picture?: Picture;
  /** On the desk. */
  ornament?: Ornament;
}

/** The first desk keeps the plant it always had. */
const ALONE: Decor[] = [
  { ornament: "plant" },
  { picture: "ari" },
  { ornament: "mug" },
  { picture: "wyatt" },
  { ornament: "cactus" },
  { ornament: "duck" },
];
/** For even more printers there's one of each. */
const TOGETHER = (["ari", "wyatt"] as const).flatMap(picture =>
  (["plant", "mug", "cactus", "duck"] as const).map(ornament => ({ picture, ornament })),
);
export const DECOR: Decor[] = [...ALONE, ...TOGETHER];

/** What a printer's desk has, by its place in the tray. */
export const decorOf = (index: number): Decor => DECOR[Math.max(0, index) % DECOR.length];
