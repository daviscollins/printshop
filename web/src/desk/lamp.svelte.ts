// The bar lamp over the desk.
import { storage } from "../lib/browser";
import { clamp } from "../lib/math";

class Lamp {
  on = $state(storage.get("lamp") !== "off");
  /** From 0, all the way left, to 1. */
  position = $state(0.5);

  constructor() {
    const saved = parseFloat(storage.get("lampX") ?? "");
    if (saved >= 0 && saved <= 1) this.position = saved;
  }

  toggle = () => {
    this.on = !this.on;
    storage.set("lamp", this.on ? "on" : "off");
  };

  move(position: number) {
    this.position = clamp(position, 0, 1);
    storage.set("lampX", this.position.toFixed(3));
  }
}

export const lamp = new Lamp();

/** Below this the desk is laid out for a phone. */
export const isNarrow = (deskWidth: number) => deskWidth < 620;

/** Where the bar hangs over a desk of this width, in pixels. */
export function lampOver(deskWidth: number, position: number) {
  const narrow = isNarrow(deskWidth);
  const width = clamp(deskWidth * 0.3, 150, 360);
  const first = narrow ? 12 : 30;
  const last = deskWidth - width - first;
  const left = first + (last - first) * position;
  return {
    left,
    width,
    right: left + width,
    center: left + width / 2,
    scale: narrow ? 0.74 : 1,
    y: narrow ? 38 : 52,
    travel: last - first,
  };
}
