// Everything on the desk throws its shadow away from the lamp. The stylesheet draws it, offset by --sx and --sy.

interface Shadow {
  el: HTMLElement;
  x: number;
  y: number;
  /** Too big to redraw its shadow while the phone is being tilted. */
  heavy: boolean;
  /** What it's set to now. */
  shown: string;
}

export class Shadows {
  #shadows: Shadow[] = [];

  /** Works out every shadow for a light at `x`, `y` on the desk. */
  measure(desk: HTMLElement, x: number, y: number) {
    const area = desk.getBoundingClientRect();
    this.#shadows = [...desk.querySelectorAll<HTMLElement>(".ams,.lite,.cal,.wm,.note,.bit")].map(el => {
      const box = el.getBoundingClientRect();
      const dx = box.left - area.left + box.width / 2 - x;
      const dy = box.top - area.top + box.height / 2 - y;
      const distance = Math.hypot(dx, dy) || 1;
      const length = 6 + Math.min(16, distance / 34);
      return {
        el,
        x: (dx / distance) * length,
        y: (dy / distance) * length + 2,
        heavy: el.matches(".ams,.lite,.note"),
        shown: "",
      };
    });
  }

  draw([leanX, leanY]: readonly [number, number], all: boolean) {
    for (const shadow of this.#shadows) {
      const x = Math.round(shadow.x + leanX * 12) + "px";
      const y = Math.round(shadow.y + leanY * 9) + "px";
      if (!all && (shadow.heavy || shadow.shown === x + y)) continue;
      shadow.shown = x + y;
      shadow.el.style.setProperty("--sx", x);
      shadow.el.style.setProperty("--sy", y);
    }
  }
}
