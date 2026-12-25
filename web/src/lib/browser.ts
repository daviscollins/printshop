// What this browser and device can do.

/** Set by the server. A guest only looks; the server refuses their changes whatever this page does. */
export const GUEST = "guest" in document.documentElement.dataset;

export const reducedMotion = matchMedia("(prefers-reduced-motion:reduce)");

/** Bambu Studio links only work on a Mac. An iPad says it's one, but has a touch screen. */
export const ON_MAC = /Mac/.test(navigator.platform) && !navigator.maxTouchPoints;

/** localStorage, which throws when the browser blocks it. */
export const storage = {
  get(key: string) {
    try {
      return localStorage.getItem(key);
    } catch {
      return null;
    }
  },
  set(key: string, value: string) {
    try {
      localStorage.setItem(key, value);
    } catch {
      // Not remembered, which is fine
    }
  },
};

export const sleep = (ms: number) => new Promise<void>(resolve => setTimeout(resolve, ms));

/** Restarts a CSS animation that a class name sets off. */
export function replay(el: Element, className: string) {
  el.classList.remove(className);
  el.getBoundingClientRect(); // makes the browser notice it's gone
  el.classList.add(className);
}
