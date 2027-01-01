// The moments the demo can jump to, so trying one doesn't take a wizard or a wait. Each is also a link: /?scene=wobble
import type { Spool } from "../types";

export const SCENES = {
  standard: "Standard",
  wobble: "Low roll printing",
  scared: "Low, not printing",
  super: "0 g, still printing",
  empty: "Roll reads empty",
  printers: "Two printers",
  plate: "Second plate printing",
  update: "Update available",
  updateFails: "Update that fails",
} as const;
export type Scene = keyof typeof SCENES;

export const isScene = (name: unknown): name is Scene => typeof name === "string" && Object.hasOwn(SCENES, name);
export const sceneInUrl = (search: string) => {
  const name = new URLSearchParams(search).get("scene");
  return isScene(name) ? name : null;
};

const LEFT: Partial<Record<Scene, number>> = { wobble: 24, scared: 24, super: 0, empty: 0 };

/**
 * Puts the spool a scene is about in that state. `was` is how it is in the demo, so nothing of another scene stays.
 * Returns which slot is being printed from, or null when no print is running.
 */
export function playScene(scene: Scene, spool: Spool, was: Spool, slots: { its: string; other: string }) {
  Object.assign(spool, was, { left: LEFT[scene] ?? was.left });
  if (scene === "empty") return null;
  return scene === "scared" ? slots.other : slots.its;
}
