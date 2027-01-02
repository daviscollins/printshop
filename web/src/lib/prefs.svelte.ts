// How this device likes the page to look and move. Kept in the browser, so a phone can differ from a computer.
import { MediaQuery } from "svelte/reactivity";
import type { Look } from "../desk/minimal";
import { storage } from "./browser";
import { heardOfHelper } from "./helper";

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

  /** The desk that was chosen here, or null to go by the printer. */
  #desk = $state(storage.get("desk") as Look | null);
  /** The card about the minimal desk was shown here. */
  #toldOfDesk = $state(storage.get("deskTold") === "yes");

  get desk() {
    return this.#desk;
  }
  set desk(to: Look | null) {
    this.#desk = to;
    if (to) storage.set("desk", to);
  }
  get toldOfDesk() {
    return this.#toldOfDesk;
  }
  tellOfDesk() {
    this.#toldOfDesk = true;
    storage.set("deskTold", "yes");
  }

  /** The projects are a list here instead of drawers on carts. */
  #listed = $state(storage.get("projects") === "list");
  get listed() {
    return this.#listed;
  }
  set listed(on: boolean) {
    this.#listed = on;
    storage.set("projects", on ? "list" : "carts");
  }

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

  /** printshop Helper is on this Mac, so project files are opened themselves, not as copies. */
  #helper = $state(storage.get("helper") === "on");
  get helper() {
    return this.#helper;
  }
  set helper(on: boolean) {
    this.#helper = on;
    storage.set("helper", on ? "on" : "off");
  }
  /** Takes in what the address says about the helper, and drops that from it. */
  #hear() {
    const heard = heardOfHelper(location.hash);
    if (heard === null) return;
    this.helper = heard;
    history.replaceState(history.state, "", location.pathname + location.search);
  }
  constructor() {
    this.#hear(); // before anything else changes the address
    addEventListener("hashchange", () => this.#hear());
    // another tab may have been the one that was told
    addEventListener("storage", e => {
      if (e.key === "helper") this.#helper = e.newValue === "on";
    });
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
