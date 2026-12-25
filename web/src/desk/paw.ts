// A cat's arm. Nothing follows a drawn path: each move sets a goal, and springs carry the paw there.
// The mitt bends at the wrist and trails behind when the arm swings. When it lifts off the desk it grows a little
// and its shadow drifts away, and it flattens when it lands.
import { clamp } from "../lib/math";
import { type Cat, FUR, furOf } from "./fur";

export type Point = [x: number, y: number];

interface Spring {
  now: number;
  speed: number;
  goal: number;
  stiffness: number;
  damping: number;
}
const spring = (now: number, stiffness: number, damping: number): Spring => ({
  now,
  speed: 0,
  goal: now,
  stiffness,
  damping,
});

// The canvas, with the middle of the paw at `originX`, `originY`. Matches .paw canvas in the stylesheet.
const WIDTH = 420;
const HEIGHT = 220;
const ORIGIN_X = 60;
const ORIGIN_Y = 110;
const DENSITY = 1.4;
const SHADOW = { width: 70, height: 37 };
/** The mitt and the forearm are stiff. The arm bends between these two, in thin slices. */
const BEND = { from: 20, to: 88, slice: 4 };
/** Springs need small steps to stay calm. In seconds. */
const STEP = 0.004;

export class Paw {
  readonly el = document.createElement("div");
  /** How much it sways while it waits: 0 is dead still. */
  sway = 1;

  #scale: number;
  /** Where the shoulder is. */
  #shoulder: Point;
  #fur: HTMLCanvasElement;
  #arm: CanvasRenderingContext2D;
  #shadow: CanvasRenderingContext2D;
  #x: Spring;
  #y: Spring;
  /** Height above the desk, where 1 is well above it. */
  #lift = spring(0.5, 160, 1);
  /** How far the wrist is turned, in radians. */
  #wrist = spring(0, 90, 1);
  /** How flat it is from landing. */
  #squash = 0;
  #age = 0;
  #phase = Math.random() * 9;

  constructor(cat: Cat, scale: number, shoulder: Point, start: Point) {
    this.#scale = scale;
    this.#shoulder = shoulder;
    this.#fur = furOf(cat);
    this.#x = spring(start[0], 90, 0.8);
    this.#y = spring(start[1], 90, 0.8);

    const canvas = (width: number, height: number) => {
      const el = document.createElement("canvas");
      el.width = width;
      el.height = height;
      this.el.append(el);
      return el.getContext("2d")!;
    };
    this.el.className = "paw";
    this.#shadow = canvas(SHADOW.width, SHADOW.height);
    this.#arm = canvas(WIDTH * DENSITY, HEIGHT * DENSITY);
    this.#draw();
  }

  get x() {
    return this.#x.now;
  }
  get y() {
    return this.#y.now;
  }

  /** Reaches for a spot. `lift` and `curl` go up to about 1; a higher `stiffness` is faster. */
  reach([x, y]: Point, lift: number, curl: number, stiffness: number) {
    this.#x.goal = x;
    this.#y.goal = y;
    this.#x.stiffness = this.#y.stiffness = Math.min(stiffness, 420);
    this.#x.damping = this.#y.damping = 1;
    this.#lift.goal = lift * 0.6;
    this.#lift.stiffness = clamp(stiffness, 120, 420);
    this.#wrist.goal = curl * 0.22;
  }

  /** Which way the wrist has to turn for the toes to swing in a direction: 1 or -1. */
  turnToward(dx: number, dy: number) {
    const angle = this.#angle();
    return Math.sign(dx * Math.sin(angle) - dy * Math.cos(angle)) || 1;
  }

  /** Moves on by a bit of time, in seconds. */
  step(seconds: number) {
    this.#age += seconds;
    const steps = Math.max(1, Math.ceil(seconds / STEP));
    const dt = seconds / steps;
    const swayX = Math.sin(this.#age * 1.1 + this.#phase) * this.sway * 0.25;
    const swayY = Math.sin(this.#age * 0.8 + this.#phase * 2) * this.sway * 0.25;
    for (let i = 0; i < steps; i++) {
      const angle = this.#angle();
      const swing = (this.#y.speed * Math.cos(angle) - this.#x.speed * Math.sin(angle)) / this.#scale;
      const wasUp = this.#lift.now > 0;
      this.#pull(this.#x, dt, swayX);
      this.#pull(this.#y, dt, swayY);
      this.#pull(this.#lift, dt);
      this.#pull(this.#wrist, dt, clamp(swing * 0.0001, -0.06, 0.06));

      if (this.#lift.now <= 0) {
        // landed
        this.#lift.now = 0;
        if (this.#lift.speed < 0) {
          if (wasUp) this.#squash = Math.min(1, -this.#lift.speed * 0.09);
          this.#lift.speed = 0;
        }
      }
      this.#squash *= Math.exp(-dt * 7);
    }
    this.#draw();
  }

  #pull(s: Spring, dt: number, offset = 0) {
    s.speed += (s.stiffness * (s.goal + offset - s.now) - 2 * s.damping * Math.sqrt(s.stiffness) * s.speed) * dt;
    s.now += s.speed * dt;
  }

  #angle = () => Math.atan2(this.#shoulder[1] - this.#y.now, this.#shoulder[0] - this.#x.now);

  #draw() {
    const lift = clamp(this.#lift.now, 0, 1.2);
    this.#drawArm();
    this.#drawShadow();
    const place = (x: number, y: number, scale: number) =>
      `translate(${x.toFixed(2)}px,${y.toFixed(2)}px) rotate(${this.#angle().toFixed(4)}rad) scale(${scale.toFixed(4)})`;
    const { x, y } = this;
    const arm = this.#arm.canvas.style;
    const shadow = this.#shadow.canvas.style;
    arm.transform = place(x, y - lift * 3, this.#scale * (1 + lift * 0.09));
    shadow.transform = place(x + 3 + lift * 7, y + 5 + lift * 15, this.#scale * (1 + lift * 0.03));
    shadow.opacity = String(0.72 - lift * 0.3);
  }

  #drawArm() {
    const g = this.#arm;
    const wrist = clamp(this.#wrist.now, -0.95, 0.95);
    const { from, to, slice } = BEND;
    g.setTransform(1, 0, 0, 1, 0, 0);
    g.clearRect(0, 0, g.canvas.width, g.canvas.height);

    const angleAt = (x: number) => {
      const t = clamp((x - from) / (to - from), 0, 1);
      return wrist * (1 - t * t * (3 - 2 * t));
    };
    /** Draws the fur from `x` on, with its start at `px`, `py`. */
    const put = (x: number, length: number, px: number, py: number, overlap: number) => {
      const angle = angleAt(x);
      const cos = Math.cos(angle) * DENSITY;
      const sin = Math.sin(angle) * DENSITY;
      const wide = 1 + this.#squash * 0.06 * clamp(1 - (x - 8) / 46, 0, 1);
      const { density, height, originX } = FUR;
      g.setTransform(cos, sin, -sin * wide, cos * wide, (ORIGIN_X + px) * DENSITY, (ORIGIN_Y + py) * DENSITY);
      g.drawImage(
        this.#fur,
        (originX + x) * density,
        0,
        (length + overlap) * density,
        height * density,
        0,
        -height / 2,
        length + overlap,
        height,
      );
    };

    let px = from * Math.cos(wrist);
    let py = from * Math.sin(wrist);
    const slices: [x: number, px: number, py: number][] = [];
    for (let x = from; x < to; x += slice) {
      slices.push([x, px, py]);
      const angle = angleAt(x + slice / 2);
      px += Math.cos(angle) * slice;
      py += Math.sin(angle) * slice;
    }
    // From the shoulder down, so the hairs of each slice cover the seam with the one before
    put(to, WIDTH - ORIGIN_X - to, px, py, 0);
    for (const [x, sx, sy] of slices.reverse()) put(x, slice, sx, sy, 6);
    put(-ORIGIN_X, ORIGIN_X + from, -ORIGIN_X * Math.cos(wrist), -ORIGIN_X * Math.sin(wrist), 1.5);

    if (document.documentElement.dataset.lamp === "off") {
      g.setTransform(1, 0, 0, 1, 0, 0);
      g.globalCompositeOperation = "source-atop";
      g.fillStyle = "#0008";
      g.fillRect(0, 0, g.canvas.width, g.canvas.height);
      g.globalCompositeOperation = "source-over";
    }
  }

  /** The same picture, shrunk to a black smudge. */
  #drawShadow() {
    const g = this.#shadow;
    g.globalCompositeOperation = "copy";
    g.imageSmoothingQuality = "high";
    g.drawImage(this.#arm.canvas, 0, 0, SHADOW.width, SHADOW.height);
    g.globalCompositeOperation = "source-in";
    g.fillStyle = "#000";
    g.fillRect(0, 0, SHADOW.width, SHADOW.height);
  }
}
