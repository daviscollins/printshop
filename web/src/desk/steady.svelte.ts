// Keeps the desk as tall as its tallest printer needs, so the mat stays as it is when moving between printers. How tall
// each was is remembered, for the page's width: a printer that isn't in front can't be measured.
import { storage } from "../lib/browser";
import { measured, tallest, type Heights } from "./heights";

const KEY = "deskHeights";

function remembered(): Heights {
  try {
    const { width, of } = JSON.parse(storage.get(KEY) ?? "");
    if (typeof width === "number" && of && Object.values(of).every(h => typeof h === "number")) return { width, of };
  } catch {
    // nothing yet
  }
  return { width: 0, of: {} };
}

class Steady {
  #known = $state.raw(remembered());
  #width = $state(0);

  heightFor(printers: string[]) {
    return this.#width === this.#known.width ? tallest(this.#known, printers) : 0;
  }

  /** Follows what's in `el`, which is on the desk of `printer`. */
  follow(el: HTMLElement, printer: string) {
    const measure = () => {
      const { top, width } = el.getBoundingClientRect();
      const bottom = Math.max(top, ...[...el.children].map(child => child.getBoundingClientRect().bottom));
      const height = Math.ceil(bottom - top);
      this.#width = Math.round(width);
      if (!height || (this.#known.width === this.#width && this.#known.of[printer] === height)) return;
      this.#known = measured(this.#known, this.#width, printer, height);
      storage.set(KEY, JSON.stringify(this.#known));
    };
    const resized = new ResizeObserver(measure);
    const watch = () => {
      for (const watched of [el, ...el.children]) resized.observe(watched);
      measure();
    };
    const changed = new MutationObserver(watch);
    changed.observe(el, { childList: true });
    watch();
    return () => {
      resized.disconnect();
      changed.disconnect();
    };
  }
}
export const steady = new Steady();
