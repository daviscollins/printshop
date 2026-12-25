// Folding phones, and the iPhone Duo's status column.
// There are two layouts, only while the phone is partly folded: "book", two pages side by side, and "laptop", one above
// the other. Open flat or closed, it's an ordinary page. This needs the Device Posture and Viewport Segments APIs,
// which are feature flags in Safari on iPhone Duo. The stylesheet does the rest, going by data-pose and data-fold.
import { dialog } from "../lib/dialog.svelte";
import { lightbox } from "../projects/lightbox.svelte";

type Pose = "" | "book" | "laptop";
/** `exact` means the browser says where the fold is. */
interface Fold {
  pose: Pose;
  exact: boolean;
}

declare global {
  interface Window {
    viewport?: { segments?: DOMRect[] | null };
  }
  interface Navigator {
    devicePosture?: EventTarget;
    standalone?: boolean;
  }
}

const root = document.documentElement;

const media = {
  sideBySide: matchMedia("(horizontal-viewport-segments: 2)"),
  stacked: matchMedia("(vertical-viewport-segments: 2)"),
  folded: matchMedia("(device-posture: folded)"),
  flat: matchMedia("(device-posture: continuous)"),
};

function readFold(): Fold {
  if (media.flat.matches) return { pose: "", exact: false };
  const segments = window.viewport?.segments;
  const [first, second] = segments?.length === 2 ? segments : [];
  if (media.sideBySide.matches || (first && second.left > first.left)) return { pose: "book", exact: true };
  if (media.stacked.matches || (first && second.top > first.top)) return { pose: "laptop", exact: true };
  if (media.folded.matches && innerWidth > 600)
    return { pose: innerWidth > innerHeight ? "book" : "laptop", exact: false };
  return { pose: "", exact: false };
}

// The Duo has a column with the clock and battery on one side. Safari may leave it out of env(), so a full-screen
// window on a screen of that size with no margins at all is taken to have one.
const DUO_SCREENS = [
  [951, 669],
  [466, 678],
];

function markStatusColumn() {
  const probe = document.createElement("i");
  probe.style.cssText =
    "position:fixed;visibility:hidden;padding:env(safe-area-inset-top,0px) env(safe-area-inset-right,0px) 0 env(safe-area-inset-left,0px)";
  document.body.append(probe);
  const { paddingTop, paddingRight, paddingLeft } = getComputedStyle(probe);
  const noMargins = [paddingTop, paddingRight, paddingLeft].every(padding => !parseFloat(padding));
  probe.remove();
  const isDuo = DUO_SCREENS.some(
    ([width, height]) => Math.abs(innerWidth - width) < 5 && Math.abs(innerHeight - height) < 5,
  );
  root.toggleAttribute("data-column", !!navigator.standalone && noMargins && isDuo);
}

/** Remembers which spool or project is at the top of the view, so folding or turning the phone doesn't lose your place. */
class Place {
  #wall: HTMLElement;
  #selector = "";
  #width = innerWidth;
  #height = innerHeight;
  #settling: ReturnType<typeof setTimeout> | undefined;

  constructor(wall: HTMLElement) {
    this.#wall = wall;
    for (const target of [wall, window]) target.addEventListener("scroll", this.#note, { passive: true });
  }

  /** The window has another width than when the place was noted. */
  get turned() {
    return innerWidth !== this.#width;
  }

  /** The part of the screen the shelves are on. They scroll by themselves while the phone is folded. */
  #view = () => (root.dataset.pose ? this.#wall.getBoundingClientRect() : { top: 0, bottom: innerHeight });

  #note = () => {
    if (this.#settling || innerWidth !== this.#width || innerHeight !== this.#height) return;
    const { top, bottom } = this.#view();
    const scrolled = root.dataset.pose ? this.#wall.scrollTop : scrollY;
    this.#selector = "";
    for (const el of document.querySelectorAll<HTMLElement>("#lib .item, #plist .dw[data-p]")) {
      const box = el.getBoundingClientRect();
      if (!box.height || box.top < top - 20) continue;
      const { id, p } = el.dataset;
      if (box.top < bottom - 40 && scrolled > 60)
        this.#selector = id ? `#lib [data-id="${CSS.escape(id)}"]` : `#plist [data-p="${CSS.escape(p!)}"]`;
      return;
    }
  };

  restore() {
    // Scrolling that comes from the new layout doesn't count
    clearTimeout(this.#settling);
    this.#settling = setTimeout(() => {
      this.#settling = undefined;
      this.#width = innerWidth;
      this.#height = innerHeight;
      if (!this.#selector) this.#note();
    }, 350);

    const el = this.#selector && document.querySelector(this.#selector);
    if (!el || !el.getClientRects().length) return; // gone, or on another cart
    const by = el.getBoundingClientRect().top - this.#view().top - 90;
    if (root.dataset.pose) this.#wall.scrollTop += by;
    else scrollBy({ top: by, behavior: "instant" });
  }
}

/** Starts watching. `wall` is the part of the page below the desk. */
export function watchFold(wall: HTMLElement) {
  const place = new Place(wall);
  let current: Fold = { pose: "", exact: false };

  function apply() {
    markStatusColumn();
    const fold = readFold();
    if (fold.pose === current.pose && fold.exact === current.exact) {
      if (place.turned) place.restore();
      return;
    }
    current = fold;
    if (fold.pose) root.dataset.pose = fold.pose;
    else delete root.dataset.pose;
    if (fold.exact) root.dataset.fold = "seg";
    else delete root.dataset.fold;
    if (dialog.isOpen) {
      dialog.reopen();
      lightbox.lift();
    }
    place.restore();
  }

  for (const query of Object.values(media)) query.addEventListener("change", apply);
  navigator.devicePosture?.addEventListener("change", apply);
  addEventListener("resize", apply);
  addEventListener("orientationchange", () => setTimeout(markStatusColumn, 400)); // the margins change a moment later
  apply();
}
