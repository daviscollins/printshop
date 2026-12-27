// Moves the spools that are nearly gone: a shiver now and then, and trembling away from the mouse when they're scared.
// It's done frame by frame because Safari shows the same movement as a CSS animation choppily.
import type { Attachment } from "svelte/attachments";
import { fearAt, SHIVER, shiverAt, type Mood } from "./moods";

interface Nerves {
  scared: boolean;
  seen: boolean;
  fear: number;
  phase: number;
  /** Which way is away from the mouse. */
  x: number;
  y: number;
}

const spools = new Map<HTMLElement, Nerves>();
let mouse: { x: number; y: number } | null = null;
let last = 0;
let frame = 0;
let rest: ReturnType<typeof setTimeout> | undefined;

function wake() {
  clearTimeout(rest);
  if (frame) return;
  last = performance.now();
  frame = requestAnimationFrame(shake);
}

function onpointermove(e: PointerEvent) {
  mouse = e.pointerType === "mouse" ? { x: e.clientX, y: e.clientY } : null;
  if ([...spools.values()].some(n => n.scared && n.seen)) wake();
}
function onpointerleave() {
  mouse = null;
}

function calm(el: HTMLElement) {
  el.style.translate = el.style.rotate = el.style.scale = "";
}

function shake(now: number) {
  frame = 0;
  const dt = Math.max(0, Math.min(0.05, (now - last) / 1000));
  last = now;
  const shiver = shiverAt(now / 1000);
  let moving = shiver > 0;
  for (const [el, n] of spools) {
    if (!n.seen) continue;
    let goal = 0;
    if (mouse && n.scared) {
      // Where it stands on the shelf, not where it has shaken to
      const { left, top, width } = el.parentElement!.getBoundingClientRect();
      const x = left + width / 2 - mouse.x;
      const y = top + el.offsetTop + el.offsetHeight / 2 - mouse.y;
      const away = Math.hypot(x, y) || 1;
      goal = fearAt(away);
      n.x = x / away;
      n.y = y / away;
    }
    n.fear += (goal - n.fear) * Math.min(1, dt * (goal > n.fear ? 9 : 2.2)); // quick to scare, slow to settle
    const { fear } = n;
    const force = Math.max(fear, shiver);
    if (fear > 0.02 || goal) moving = true;
    if (force < 0.02) {
      calm(el);
      continue;
    }
    n.phase += dt * (28 + 34 * force);
    const jitter = Math.sin(n.phase) + 0.45 * Math.sin(n.phase * 1.73 + 1);
    const x = n.x * 6 * fear + jitter * 1.6 * force;
    const y = n.y * 2.5 * fear + Math.sin(n.phase * 1.31) * 0.6 * force;
    el.style.translate = `${x.toFixed(2)}px ${y.toFixed(2)}px`;
    el.style.rotate = `${(jitter * 1.3 * force).toFixed(2)}deg`;
    el.style.scale = (1 - 0.06 * fear).toFixed(3);
  }
  if (![...spools.values()].some(n => n.seen)) return;
  if (moving) frame = requestAnimationFrame(shake);
  else rest = setTimeout(wake, (SHIVER.every - ((now / 1000) % SHIVER.every)) * 1000);
}

/** For a spool's picture on the shelf. */
export const nervous = (mood: Mood): Attachment<HTMLElement> => {
  return el => {
    if (mood !== "shaky" && mood !== "scared") return;
    const nerves: Nerves = { scared: mood === "scared", seen: false, fear: 0, phase: Math.random() * 6, x: 0, y: 0 };
    if (!spools.size) {
      addEventListener("pointermove", onpointermove, { passive: true });
      document.documentElement.addEventListener("pointerleave", onpointerleave);
    }
    spools.set(el, nerves);
    const inView = new IntersectionObserver(entries => {
      nerves.seen = entries.at(-1)!.isIntersecting;
      if (nerves.seen) wake();
    });
    inView.observe(el);
    return () => {
      inView.disconnect();
      spools.delete(el);
      calm(el);
      if (spools.size) return;
      removeEventListener("pointermove", onpointermove);
      document.documentElement.removeEventListener("pointerleave", onpointerleave);
      cancelAnimationFrame(frame);
      clearTimeout(rest);
      frame = 0;
    };
  };
};
