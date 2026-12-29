// Unfolds and folds a <details>, moving what's below along. CSS can animate a height to `auto` by itself, but not in
// Safari, where it opened in one jump.

const FULL = 340; // ms, for the whole way
const SHORTEST = 0.45; // of that, for the little that's left when it turns around

/** How long a fold takes: less when it's turned around partway. */
export function foldTime(from: number, to: number, height: number) {
  const part = height ? Math.min(1, Math.abs(to - from) / height) : 0;
  return part && Math.round(FULL * Math.max(SHORTEST, part));
}

/** How much empty room the end of a page needs, for its scroll position to stay possible. */
export const roomFor = (seenTo: number, height: number) => Math.max(0, Math.ceil(seenTo - height));

const folding = new WeakMap<HTMLDetailsElement, { move: Animation; release: () => void }>();
export const isFolding = (details: HTMLDetailsElement) => folding.has(details);

/** `body` is the one element in `details` after its summary, and clips what's in it. `atOnce` leaves out the movement. */
export function fold(details: HTMLDetailsElement, body: HTMLElement, open: boolean, atOnce = false) {
  const running = folding.get(details);
  if (!running && details.open === open) return;
  const from = details.open ? body.getBoundingClientRect().height : 0;
  running?.move.cancel();
  folding.delete(details);
  details.open = true;
  const height = body.offsetHeight;
  const to = open ? height : 0;
  const release = holdRoom(details, open ? 0 : height);

  running?.release(); // after the new one has its own

  const finish = () => {
    details.open = open;
    release();
  };
  const duration = atOnce ? 0 : foldTime(from, to, height);
  if (!duration) return finish();
  // It keeps its last height until `finish` is done, or the whole of it would flash up for a frame
  const move = body.animate(
    { height: [`${from}px`, `${to}px`] },
    { duration, easing: "cubic-bezier(0.4, 0, 0.1, 1)", fill: "forwards" },
  );
  folding.set(details, { move, release });
  move.onfinish = () => {
    folding.delete(details);
    finish();
    move.cancel();
  };
}

interface Held {
  room: number;
  /** How many folds are under way. The page's height says nothing until they're done. */
  folds: number;
  trim: () => void;
}
const rooms = new WeakMap<HTMLElement, Held>();

/**
 * Closing something near the end of a card makes the card shorter than it's scrolled, and everything would slide down.
 * So its content (`.pg`) keeps some room at the end, and gives it back as it's scrolled up.
 */
function holdRoom(details: HTMLElement, shrinksBy: number) {
  const scroller = details.closest<HTMLElement>("dialog");
  const page = details.closest<HTMLElement>(".pg");
  if (!scroller || !page) return () => {};
  const held = rooms.get(page) ?? { room: 0, folds: 0, trim: () => {} };
  const set = (room: number) => {
    held.room = room;
    page.style.setProperty("--room", `${room}px`);
  };
  const needed = (shorter = 0) =>
    roomFor(scroller.scrollTop + scroller.clientHeight, scroller.scrollHeight - held.room - shorter);
  if (!rooms.has(page)) {
    rooms.set(page, held);
    held.trim = () => {
      if (held.folds) return;
      const room = Math.min(held.room, needed());
      if (room !== held.room) set(room);
      if (room) return;
      scroller.removeEventListener("scroll", held.trim);
      rooms.delete(page);
    };
    scroller.addEventListener("scroll", held.trim, { passive: true });
  }
  held.folds++;
  set(Math.max(held.room, needed(shrinksBy)));
  return () => {
    held.folds--;
    held.trim();
  };
}
