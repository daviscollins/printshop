// The cats. If nobody touches anything for a while, a paw may knock a tool off the desk. A treat brings both.
import { about, between, clamp, coin } from "../lib/math";
import { prefs } from "../lib/prefs.svelte";
import type { Clutter } from "./clutter.svelte";
import { furOf, type Cat } from "./fur";
import { isNarrow } from "./lamp.svelte";
import type { Bit } from "./layout";
import { Paw, type Point } from "./paw";
import { TREAT } from "./tools";

/** How long to wait for before a cat shows up, in milliseconds. */
const PATIENCE = { first: [12_000, 22_000], again: [35_000, 80_000], retry: 20_000 } as const;
const TOUCHES = ["pointerdown", "pointermove", "keydown", "wheel", "touchstart", "scroll"];

/** Whether they're welcome: they're switched on, and big movements are. */
export const catsAbout = () => prefs.has("cats") && !prefs.reduced;

/** Moves, each at its own time in seconds. */
class Moves {
  #queue: { at: number; move: () => void }[] = [];
  #end = 0;

  /** After the ones before it, and then waits. */
  then(wait: number, move: () => void) {
    this.at(this.#end, move);
    this.#end += wait;
    return this;
  }
  at(time: number, move: () => void) {
    this.#queue.push({ at: time, move });
    this.#queue.sort((a, b) => a.at - b.at);
  }
  run(now: number) {
    while (this.#queue.length && this.#queue[0].at <= now) this.#queue.shift()!.move();
  }
  clear() {
    this.#queue = [];
    this.#end = 0;
  }
}

/** Runs `step` for every frame, with the seconds since the last one, until it returns false. */
function animate(step: (dt: number) => boolean) {
  let last = performance.now();
  const frame = (now: number) => {
    const dt = clamp((now - last) / 1000, 0, 0.05);
    last = now;
    if (step(dt)) requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
}

/** Which side of the desk the cat is on: it's next to the table, not on it. */
interface Edge {
  /** Toward the edge. */
  out: Point;
  /** From the middle of the tool to the edge. */
  distance: number;
  /** From the closest part of the tool to the edge. */
  gap: number;
}

export class Cats {
  treating = $state(false);
  #layer: HTMLElement;
  #desk: HTMLElement;
  #clutter: Clutter;
  #lastTouch = Date.now();
  #patience = between(...PATIENCE.first);
  /** Startles the paw that's reaching for something, if it hasn't got it yet. */
  #scare: (() => void) | null = null;
  #next: Cat = coin() ? "ari" : "wyatt";
  #timer: ReturnType<typeof setInterval>;

  constructor(desk: HTMLElement, layer: HTMLElement, clutter: Clutter) {
    this.#desk = desk;
    this.#layer = layer;
    this.#clutter = clutter;
    for (const type of TOUCHES) addEventListener(type, this.#touched, { passive: true, capture: true });
    document.addEventListener("visibilitychange", this.#touched);
    this.#timer = setInterval(() => {
      if (document.hidden || Date.now() - this.#lastTouch <= this.#patience) return;
      if (!this.#swat()) this.#lastTouch = Date.now() - PATIENCE.retry;
    }, 1000);

    // Painting the fur takes a moment, so do it while nothing else is going on
    const paint = () => {
      if (!catsAbout()) return;
      furOf("ari");
      furOf("wyatt");
    };
    if ("requestIdleCallback" in window) requestIdleCallback(paint);
    else setTimeout(paint, 3000); // Safari
  }

  destroy() {
    for (const type of TOUCHES) removeEventListener(type, this.#touched, { capture: true });
    document.removeEventListener("visibilitychange", this.#touched);
    clearInterval(this.#timer);
  }

  #touched = () => {
    this.#rest(PATIENCE.first);
    this.#scare?.();
  };

  #rest([min, max]: readonly [number, number]) {
    this.#lastTouch = Date.now();
    this.#patience = between(min, max);
  }

  /** The edge a tool can be knocked over, if it's close enough to one. */
  #edgeOf(bit: Bit): Edge | undefined {
    const { width, height } = this.#desk.getBoundingClientRect();
    const xs = bit.spine.map(p => p[0]);
    const ys = bit.spine.map(p => p[1]);
    const edges: Edge[] = [
      { out: [0, 1], distance: height - bit.y, gap: height - Math.max(...ys) - bit.reach },
      { out: [-1, 0], distance: bit.x, gap: Math.min(...xs) - bit.reach },
      { out: [1, 0], distance: width - bit.x, gap: width - Math.max(...xs) - bit.reach },
    ];
    return edges.filter(e => e.gap < 34 && e.distance < 105).sort((a, b) => a.distance - b.distance)[0];
  }

  /** The tools that can be reached, and are on the screen. */
  #targets() {
    if (!prefs.has("clutter")) return []; // nothing is out
    const { top, height } = this.#desk.getBoundingClientRect();
    const from = Math.max(0, -top) + 60;
    const to = Math.min(height, innerHeight - top) - 6;
    const frontVisible = to > height - 10;
    return this.#clutter.bits.flatMap(bit => {
      const edge = this.#edgeOf(bit);
      return edge && bit.y > from && bit.y < to && (edge.out[1] === 0 || frontVisible) ? [{ bit, edge }] : [];
    });
  }

  /** Reaches up from behind the edge, taps something a few times, then sweeps it off. Says whether there was anything. */
  #swat() {
    if (this.#clutter.busy || !catsAbout() || document.querySelector("dialog[open]")) return false;
    const targets = this.#targets();
    if (!targets.length) return false;
    const {
      bit,
      edge: { out, distance },
    } = targets[Math.floor(Math.random() * targets.length)];
    const el = this.#desk.querySelector<HTMLElement>(`[data-bit="${bit.tool}"]`);
    const drawing = el?.querySelector("svg");
    if (!el || !drawing) return false;

    const width = this.#desk.clientWidth;
    const scale = isNarrow(width) ? 0.62 : 0.85;
    // At the front it comes from the left or the right, unless there's no room for an arm there
    const from = bit.x < 110 ? 1 : bit.x > width - 110 ? -1 : coin() ? -1 : 1;
    const side: Point = out[1] ? [from, 0] : [0, 1];
    const flight = distance + 110 * bit.scale;
    const spin = between(30, 95) * (coin() ? -1 : 1);

    // Everything is measured from the tool: `far` toward the edge the cat is behind, `across` to the side it comes from
    const spot = (far: number, across: number): Point => [
      bit.x + out[0] * far + side[0] * across * scale,
      bit.y + out[1] * far + side[1] * across * scale,
    ];
    const cat = this.#next;
    const heavy = cat === "ari" ? 1 : 1.2;
    this.#next = cat === "ari" ? "wyatt" : "ari";
    const paw = new Paw(cat, scale, spot(distance + 420, 95), spot(distance + 75, 95));
    const reach = (far: number, across: number, lift: number, curl: number, stiffness: number) =>
      paw.reach(spot(far, across), lift, curl * paw.turnToward(-side[0], -side[1]), stiffness);

    this.#clutter.busy = true;
    this.#layer.append(paw.el);
    el.classList.add("moving");

    /** How far the tool has moved and turned, and where it's going. */
    const moved = { far: 0, turn: 0 };
    const goal = { far: 0, turn: 0 };
    /** While the paw is on it, the tool moves along. This is how far ahead the paw is. */
    let hold: number | null = null;
    let time = 0;
    let done = false;
    const pawFar = () => (paw.x - bit.x) * out[0] + (paw.y - bit.y) * out[1];

    const finish = (lost: boolean) => {
      done = true;
      paw.el.remove();
      el.classList.remove("moving");
      this.#scare = null;
      this.#clutter.busy = false;
      if (lost) this.#clutter.lose(bit);
      this.#rest(PATIENCE.again);
      this.#clutter.deal(); // if the desk changed size meanwhile
    };

    const moves = new Moves();
    const lip = distance - 34 * scale;
    // Toes over the edge
    moves.then(0.24, () => reach(lip + 4, 95, 0.8, 0.5, 190)).then(about(0.32), () => reach(lip, 95, 0, 0, 420));
    if (Math.random() < 0.3) {
      // Pats around for it
      const across = 95 + between(-26, 8);
      moves
        .then(0.13, () => reach(lip - 5, across, 0.55, 0.45, 380))
        .then(about(0.2), () => reach(lip - 2, across, 0, -0.12, 700));
    }
    moves
      .then(about(0.45), () => (paw.sway = 0.3)) // freezes
      .then(0.42, () => {
        // creeps around behind it, wrist cocked
        paw.sway = 1;
        reach(-8, 88, 0.4, -0.25, 60);
      })
      .then(about(0.42), () => reach(-19, 40, 0.75, -0.6, 75));

    // Smack, and up again. Then it waits to see who's watching.
    const taps = coin() ? 1 : 2;
    let far = 0;
    for (let i = 0; i < taps; i++) {
      far += i ? between(5, 7) : between(3, 5);
      const to = far;
      const turn = between(2, 6) * (i % 2 ? -1 : 1);
      const last = i === taps - 1;
      moves
        .then(0.12, () => reach(to - 1, 3, 0, 0.4, 1500))
        .then(0.12 * heavy, () => Object.assign(goal, { far: to, turn }))
        .then(last ? between(0.5, 0.95) : about(0.5 * heavy), () => {
          reach(to - 21, 38, 0.8, -0.65, 380);
          if (last) paw.sway = 1.8;
        });
    }

    moves
      .then(0.12, () => {
        this.#scare = null; // too late now
        paw.sway = 0;
        reach(far - 3, 1, 0, 0.5, 1100);
      })
      .then(about(0.24), () => {
        // hooks it
        hold = pawFar() - moved.far;
        goal.turn += spin * 0.08;
      })
      .then(0.4, () => {
        // drags it to the edge
        goal.turn += spin * 0.25;
        reach(far + (distance - far) * 0.74, 4, 0, 0.5, 110);
      })
      .then(0.09, () => reach(distance + 46, -6, 0.1, -0.5, 900))
      .then(0.3, () => {
        // and off it goes
        hold = null;
        Object.assign(goal, { far: flight, turn: spin });
      })
      .then(0.32, () => reach(distance + 150, 60, 0.5, 0, 200))
      .then(0, () => finish(true));

    this.#scare = () => {
      this.#scare = null;
      moves.clear();
      reach(distance + 150, 95, 0.9, 0, 620);
      moves.at(time + 0.3, () => {
        // It stays where it was tapped to
        bit.x += out[0] * moved.far;
        bit.y += out[1] * moved.far;
        bit.spine = bit.spine.map(([x, y]) => [x + out[0] * moved.far, y + out[1] * moved.far]);
        bit.angle += moved.turn;
        el.style.left = bit.x + "px";
        el.style.top = bit.y + "px";
        el.style.transform = "";
        finish(false);
      });
    };

    animate(dt => {
      time += dt;
      moves.run(time);
      if (done) return false;
      paw.step(dt);
      if (hold != null) goal.far = Math.max(goal.far, pawFar() - hold);
      const share = 1 - Math.exp(-dt * (hold != null ? 40 : 15));
      moved.far += (goal.far - moved.far) * share;
      moved.turn += (goal.turn - moved.turn) * share * 0.8;
      el.style.transform = `translate(${out[0] * moved.far}px,${out[1] * moved.far}px)`;
      drawing.style.rotate = (bit.angle + moved.turn).toFixed(1) + "deg";
      return true;
    });
    return true;
  }

  /** The clearest stretch along the front of the desk, with a little luck in it. */
  #landingSpot(min: number, max: number, y: number, halfWidth: number) {
    const area = this.#desk.getBoundingClientRect();
    const inTheWay = [...this.#desk.querySelectorAll(".cal,.ams,.lite,.tape")]
      .map(el => el.getBoundingClientRect())
      .filter(box => box.bottom - area.top > y - 26);
    const covered = (x: number) =>
      inTheWay.reduce(
        (sum, box) =>
          sum +
          Math.max(0, Math.min(box.right - area.left, x + halfWidth) - Math.max(box.left - area.left, x - halfWidth)),
        0,
      );
    return Array.from({ length: 14 }, () => between(min, max))
      .map(x => ({ x, cost: covered(x) + Math.random() * 30 }))
      .sort((a, b) => a.cost - b.cost)[0].x;
  }

  /** A treat drops near the front, both cats bat it back and forth, and one of them wins. */
  treat = () => {
    if (this.#clutter.busy || !catsAbout()) return;
    const { clientWidth: width, clientHeight: height } = this.#desk;
    const narrow = isNarrow(width);
    const scale = narrow ? 0.62 : 0.85;
    const unit = narrow ? 0.74 : 1;
    const treatScale = narrow ? 0.72 : 0.95;
    const reachable = 120 * unit;
    const min = Math.max(reachable, width * 0.2);
    const max = Math.max(min + 1, Math.min(width - reachable - 30, width * 0.8));
    const top = height - (narrow ? 44 : 62);
    const left = this.#landingSpot(min, max, top, reachable * 0.6);

    this.#clutter.busy = this.treating = true;
    this.#scare = null;
    const treat = document.createElement("div");
    const shadow = document.createElement("div");
    treat.className = "treat";
    treat.innerHTML = `<svg viewBox="-24 -17 48 34" width="48" height="34">${TREAT}</svg>`;
    shadow.className = "tsh";

    /** Ari sits on the left, Wyatt on the right. */
    type Side = -1 | 1;
    const sit = (cat: Cat, side: Side) =>
      new Paw(cat, scale, [left + side * 96 * unit, height + 420], [left + side * 88 * unit, height + 70]);
    const cats = { [-1]: sit("ari", -1), 1: sit("wyatt", 1) } as Record<Side, Paw>;
    this.#layer.append(shadow, treat, cats[-1].el, cats[1].el);

    // All measured from where the treat lands. A positive curl swings the toes inward.
    const reach = (side: Side, x: number, y: number, lift: number, curl: number, stiffness: number) =>
      cats[side].reach([left + x * unit, top + y * unit], lift, curl * cats[side].turnToward(-side, 0), stiffness);
    const now = { x: 0, y: 0, turn: 0 };
    const goal = { x: 0, y: 0, turn: 0 };
    /** Who has it, and where it is under the paw. */
    let held: { by: Side; x: number; y: number } | null = null;
    let time = 0;
    let over = false;
    const push = (x: number, y: number, turn: number) => {
      goal.x = clamp(x, -44, 44);
      goal.y = y;
      goal.turn += turn;
    };

    const moves = new Moves();
    const at = (when: number, move: () => void) => moves.at(when + (Math.random() - 0.5) * 0.05, move);
    /** One smack: up with the wrist cocked, down fast, contact, back. */
    const smack = (when: number, side: Side, x: () => number, by: number, back = 30) => {
      at(when - 0.24, () => reach(side, x() + side * 34, 24, 0.85, -0.7, 420));
      at(when, () => reach(side, x() + side * 4, 19, 0, 0.45, 1500));
      if (by) moves.at(when + 0.12, () => push(now.x + by, goal.y + between(-2, 2), by * between(4, 7)));
      at(when + 0.27, () => reach(side, x() + side * back, 27, 0.7, -0.5, 400));
    };
    const treatX = () => clamp(goal.x, -40, 40);
    const away = (height - top) / unit;
    const first: Side = coin() ? -1 : 1;
    const second = -first as Side;
    const winner: Side = coin() ? -1 : 1;
    const loser = -winner as Side;

    // Two sets of toes over the edge
    for (const [side, when] of [
      [first, 0.5],
      [second, 0.78],
    ] as const) {
      at(when, () => reach(side, side * 84, 30, 0.8, 0.45, 200));
      at(when + 0.22, () => reach(side, side * 82, 27, 0, 0, 500));
    }
    // The first cat tests it. The other one flinches, then sends it back.
    at(1.02, () => reach(first, first * 66, 14, 0.5, -0.35, 90));
    smack(1.36, first, treatX, -first * 26);
    at(1.85, () => reach(second, second * 78, 16, 0.8, -0.7, 150));
    at(1.95, () => reach(first, first * 74, 22, 0, 0, 160));
    smack(2.2, second, treatX, first * 62, 40);
    // Back and forth once more
    smack(2.52, first, treatX, -first * between(14, 24), 26);
    smack(3.02, second, treatX, -second * between(14, 24), 26);
    // One of them pins it, and the other one smacks that paw
    moves.at(3.62, () => push(0, 0, 40));
    at(3.68, () => reach(winner, 2, 16, 0, 0.5, 1300));
    moves.at(3.8, () => {
      const paw = cats[winner];
      held = { by: winner, x: now.x - (paw.x - left) / unit, y: now.y - (paw.y - top) / unit };
      paw.sway = 0;
    });
    smack(3.92, loser, () => winner * 22, 0, 24);
    // It goes over the edge in tugs, and the loser pats around where it was
    at(4.3, () => reach(winner, winner * 16, 32, 0, 0.55, 260));
    at(4.56, () => reach(winner, winner * 22, 46, 0, 0.5, 260));
    at(4.8, () => reach(winner, winner * 60, away + 90, 0, 0.5, 240));
    smack(4.98, loser, () => 0, 0, 20);
    at(5.3, () => reach(loser, loser * 2, 5, 0, 0.1, 300));
    at(5.75, () => reach(loser, loser * 84, away + 80, 0.5, 0, 80));
    moves.at(6.65, () => (over = true));

    const FALL = 0.42;
    const HOP = 0.62;
    animate(dt => {
      time += dt;
      moves.run(time);
      if (over || document.hidden) {
        this.#layer.replaceChildren();
        this.#clutter.busy = this.treating = false;
        this.#rest(PATIENCE.first);
        this.#clutter.deal();
        return false;
      }
      cats[-1].step(dt);
      cats[1].step(dt);
      if (held) {
        goal.x = (cats[held.by].x - left) / unit + held.x;
        goal.y = (cats[held.by].y - top) / unit + held.y;
      }
      const share = 1 - Math.exp(-dt * (held ? 45 : 13));
      now.x += (goal.x - now.x) * share;
      now.y += (goal.y - now.y) * share;
      now.turn += (goal.turn - now.turn) * share;

      // It falls from above the desk and hops once
      const height =
        time < FALL
          ? (1 - (time / FALL) ** 2) * (top + 50)
          : time < HOP
            ? Math.sin(((time - FALL) / (HOP - FALL)) * Math.PI) * 9
            : 0;
      const air = Math.min(1, height / 90);
      const x = left + now.x * unit;
      const y = top + now.y * unit - height;
      const turn = now.turn - 220 * (1 - Math.min(1, time / HOP));
      treat.style.transform = `translate(${x}px,${y}px) rotate(${turn}deg) scale(${treatScale * (1 + air * 0.5)})`;
      shadow.style.transform = `translate(${x + 2 + air * 5}px,${y + 4 + air * 17}px) scale(${treatScale * (0.86 + air * 0.5)},${treatScale * (0.52 + air * 0.4)})`;
      shadow.style.opacity = String(1 - air * 0.45);
      return true;
    });
  };
}
