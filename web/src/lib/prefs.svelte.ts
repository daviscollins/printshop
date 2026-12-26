// How this device likes the page to look and move. Kept in the browser, so a phone can differ from a computer.
import { MediaQuery } from "svelte/reactivity";
import { storage } from "./browser";

/** "less" leaves out the big movements: cats, rolling carts, cards that fly. "none" leaves out all of them. */
export type Motion = "full" | "less" | "none";
type Extra = "clutter" | "cats" | "sparkles";

class Prefs {
  /** Until it's chosen here, it goes by the device's own reduce motion setting. */
  #motion = $state(storage.get("motion") as Motion | null);
  #device = new MediaQuery("prefers-reduced-motion: reduce");
  #shown = $state({
    clutter: storage.get("clutter") !== "off",
    cats: storage.get("cats") !== "off",
    sparkles: storage.get("sparkles") !== "off",
  });

  get motion(): Motion {
    return this.#motion ?? (this.#device.current ? "none" : "full");
  }
  set motion(to: Motion) {
    this.#motion = to;
    storage.set("motion", to);
  }
  /** No big movements. */
  get reduced() {
    return this.motion !== "full";
  }
  /** Nothing moves or fades. */
  get still() {
    return this.motion === "none";
  }

  /** Whether an extra is on. */
  has(extra: Extra) {
    return this.#shown[extra];
  }
  show(extra: Extra, on: boolean) {
    this.#shown[extra] = on;
    storage.set(extra, on ? "on" : "off");
  }
}

export const prefs = new Prefs();
