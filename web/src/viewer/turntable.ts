// Turning a model by hand: drag to turn, pinch or Command-scroll to zoom, double-click to go close, or the keyboard.
import type { Attachment } from "svelte/attachments";
import { reducedMotion } from "../lib/browser";
import { START, type ModelView } from "./view";

const CLOSE_UP = 0.42;
const KEYS: Record<string, (view: ModelView) => void> = {
  ArrowLeft: view => view.turn(0.15, 0),
  ArrowRight: view => view.turn(-0.15, 0),
  ArrowUp: view => view.turn(0, 0.1),
  ArrowDown: view => view.turn(0, -0.1),
  "+": view => view.zoomTo(view.zoom - 0.1),
  "=": view => view.zoomTo(view.zoom - 0.1),
  "-": view => view.zoomTo(view.zoom + 0.1),
};

/** What Safari sends for a pinch on a trackpad. */
type GestureEvent = UIEvent & { scale: number };

/** `current` gives the view that's on the canvas, once there is one. */
export const turntable =
  (current: () => ModelView | undefined): Attachment<HTMLCanvasElement> =>
  canvas => {
    const fingers = new Map<number, { x: number; y: number }>();
    let startSpread = 0;
    let startZoom = 1;
    const spread = () => {
      const [a, b] = [...fingers.values()];
      return Math.hypot(a.x - b.x, a.y - b.y);
    };

    canvas.onpointerdown = e => {
      const view = current();
      canvas.setPointerCapture(e.pointerId);
      fingers.set(e.pointerId, { x: e.clientX, y: e.clientY });
      if (!view) return;
      view.held = true;
      view.spin = { yaw: 0, pitch: 0 };
      if (fingers.size === 2) {
        startSpread = spread();
        startZoom = view.zoom;
      }
    };

    canvas.onpointermove = e => {
      const view = current();
      const last = fingers.get(e.pointerId);
      if (!last || !view) return;
      fingers.set(e.pointerId, { x: e.clientX, y: e.clientY });
      if (fingers.size === 2) return view.zoomTo((startZoom * startSpread) / Math.max(20, spread()));
      view.spin = { yaw: (last.x - e.clientX) * 0.0085, pitch: (e.clientY - last.y) * 0.0065 };
      view.turn(view.spin.yaw, view.spin.pitch);
    };

    canvas.onpointerup = canvas.onpointercancel = e => {
      const view = current();
      fingers.delete(e.pointerId);
      if (!view || fingers.size) return;
      view.held = false;
      if (reducedMotion.matches) view.spin = { yaw: 0, pitch: 0 };
      view.touch();
    };

    canvas.ondblclick = () => {
      const view = current();
      if (!view) return;
      const far = view.zoom > 0.7;
      if (!far) Object.assign(view, START);
      view.zoomTo(far ? CLOSE_UP : 1);
    };

    canvas.onkeydown = e => {
      const view = current();
      const move = KEYS[e.key];
      if (!view || !move) return;
      e.preventDefault();
      move(view);
    };

    // Without Command or Control, scrolling scrolls the card. A pinch on a trackpad arrives as Control-scroll.
    canvas.addEventListener(
      "wheel",
      e => {
        const view = current();
        if (!view || !(e.ctrlKey || e.metaKey)) return;
        e.preventDefault();
        view.zoomTo(view.zoom * Math.exp(e.deltaY * 0.01));
      },
      { passive: false },
    );
    canvas.addEventListener("gesturestart", e => {
      e.preventDefault();
      startZoom = current()?.zoom ?? 1;
    });
    canvas.addEventListener("gesturechange", e => {
      e.preventDefault();
      if (fingers.size < 2) current()?.zoomTo(startZoom / (e as GestureEvent).scale);
    });
  };
