// On a phone, leaning it moves the light's reflections and the shadows a little.
import { storage } from "../lib/browser";
import { clamp } from "../lib/math";
import { prefs } from "../lib/prefs.svelte";
import { toast } from "../lib/toast.svelte";

type Vec2 = [number, number];
/** iPhone asks for permission first, and only after a tap. */
type AskingEvent = typeof DeviceOrientationEvent & { requestPermission?: () => Promise<"granted" | "denied"> };

const RADIANS = Math.PI / 180;
const FRAME = 32; // milliseconds; half the frames are enough for this

export class Tilt {
  on = $state(false);
  /** The phone is sending how it's held. */
  #sensing = $state(false);
  #turnedOff = $state(storage.get("tilt") === "off");

  #event = matchMedia("(pointer:coarse)").matches
    ? (globalThis.DeviceOrientationEvent as AskingEvent | undefined)
    : undefined;
  #asks = typeof this.#event?.requestPermission === "function";
  /** Whether to show the button. Android can only tell that there's a sensor once it sends something. */
  available = $derived(!!this.#event && !prefs.reduced && (this.#asks || this.#sensing || this.#turnedOff));

  #onlean: (x: number, y: number) => void;
  /** How it's held when it counts as level. */
  #level: Vec2 | null = null;
  #goal: Vec2 = [0, 0];
  #now: Vec2 = [0, 0];
  #frame = 0;
  #lastFrame = 0;
  #listeners = new AbortController();

  /** `onlean` gets how far the phone leans to the side and forward, from -1 to 1. */
  constructor(onlean: (x: number, y: number) => void) {
    this.#onlean = onlean;
    const { signal } = this.#listeners;
    const startOver = () => (this.#level = null);
    document.addEventListener("visibilitychange", startOver, { signal });
    screen.orientation?.addEventListener("change", startOver, { signal });
    if (!this.#event) return;
    // Once it's been switched on, the first tap of a later visit picks it up again
    if (this.#asks && storage.get("tilt") === "on") {
      addEventListener("click", () => this.on || prefs.reduced || this.#ask(false), { once: true, signal });
    }
  }

  /** Stops when motion is reduced, and picks up again when it isn't, where that takes no tap. */
  follow() {
    if (prefs.reduced) {
      if (this.on) this.#stop();
    } else if (this.#event && !this.#asks && !this.#turnedOff && !this.on) this.#start();
  }

  destroy() {
    this.#listeners.abort();
    removeEventListener("deviceorientation", this.#read);
    cancelAnimationFrame(this.#frame);
  }

  toggle = () => {
    if (!this.on) return this.#ask(true);
    this.#stop();
    this.#remember(false);
  };

  #remember(on: boolean) {
    this.#turnedOff = !on;
    storage.set("tilt", on ? "on" : "off");
  }

  /** `explain` says what went wrong, for when the button was pressed. */
  async #ask(explain: boolean) {
    try {
      const allowed = !this.#asks || (await this.#event!.requestPermission!()) === "granted";
      this.#remember(allowed);
      if (allowed) this.#start();
      else if (explain) toast("Motion access was turned down. Quit and reopen to be asked again.");
    } catch {
      if (explain) toast("Motion access isn't available here");
    }
  }

  #start() {
    this.on = true;
    addEventListener("deviceorientation", this.#read);
  }

  #stop() {
    this.on = this.#sensing = false;
    this.#level = null;
    removeEventListener("deviceorientation", this.#read);
    this.#goal = [0, 0];
    this.#move();
  }

  #read = ({ beta, gamma }: DeviceOrientationEvent) => {
    if (beta == null || gamma == null) return;
    this.#sensing = true;
    // Which way is down, turned along with the screen
    const x = Math.cos(beta * RADIANS) * Math.sin(gamma * RADIANS);
    const y = -Math.sin(beta * RADIANS);
    const turned = (screen.orientation?.angle ?? 0) * RADIANS;
    const down: Vec2 = [x * Math.cos(turned) - y * Math.sin(turned), x * Math.sin(turned) + y * Math.cos(turned)];

    let level = this.#level;
    if (!level || Math.hypot(down[0] - level[0], down[1] - level[1]) > 0.8) level = down;
    // However it's being held soon counts as level, so the light always drifts back to where the lamp is
    const settle = (from: number, to: number) => from + (to - from) * 0.006;
    this.#level = [settle(level[0], down[0]), settle(level[1], down[1])];
    const lean = (axis: 0 | 1) => clamp((down[axis] - this.#level![axis]) * 2.6, -1, 1);
    this.#goal = [lean(0), lean(1)];
    this.#move();
  };

  #move() {
    this.#frame ||= requestAnimationFrame(now => this.#step(now));
  }

  #step(now: number) {
    this.#frame = 0;
    if (now - this.#lastFrame < FRAME) return this.#move();
    this.#lastFrame = now;
    const [x, y] = this.#now;
    const dx = this.#goal[0] - x;
    const dy = this.#goal[1] - y;
    this.#now = [x + dx * 0.22, y + dy * 0.22];
    if (Math.max(Math.abs(dx), Math.abs(dy)) <= 0.004) return;
    this.#onlean(...this.#now);
    this.#move();
  }
}
