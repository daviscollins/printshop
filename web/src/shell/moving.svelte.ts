// Moving from one printer's desk to another's: its things slide off to one side, and the next ones come from the other.
// The mat, the lamp and the cats stay. The same happens at the same time on the Equipment tab's desk.
import { tick } from "svelte";
import { deskFor } from "../desk/minimal";
import { modelOf } from "../lib/models";
import { prefs } from "../lib/prefs.svelte";
import { shop } from "../store.svelte";

const THINGS = "#printer, #panel-equipment .scn";
const LEAVE = "cubic-bezier(.5, 0, .9, .6)";
const ARRIVE = "cubic-bezier(.1, .5, .3, 1)";

class Moving {
  /** Where to, while something is sliding. The tray shows it right away. */
  to = $state<string | null>(null);
}
export const moving = new Moving();

/** Moves to a printer's desk. Pressing another one on the way goes there instead. */
export async function goTo(printer: string) {
  const under_way = moving.to !== null;
  moving.to = printer;
  if (under_way) return;
  const page = document.documentElement;
  try {
    while (moving.to !== shop.data?.desk) {
      const all = shop.data?.printers ?? [];
      const at = (id?: string | null) => all.findIndex(p => p.id === id);
      if (at(moving.to) < 0) break; // it was just removed
      if (!slides(shop.data?.model, all[at(moving.to)].model)) {
        shop.sitAt(moving.to);
        break;
      }
      const from = at(shop.data?.desk);
      const side = Math.sign(at(moving.to) - from);
      page.dataset.moving = "";
      const left = slide("0", `${-side * 110}vw`, LEAVE);
      await ended(left);
      // Whichever was pressed last by now
      if (at(moving.to) >= 0) shop.sitAt(moving.to);
      await tick();
      const came = slide(`${side * 110}vw`, "0", ARRIVE);
      for (const a of left) a.cancel();
      await ended(came);
    }
  } finally {
    moving.to = null;
    delete page.dataset.moving;
  }
}

/** Between a desk and a minimal one the whole top of the page changes, so there's nothing to slide. */
const slides = (from?: string, to?: string) => !prefs.reduced && !document.hidden && lookOf(from) === lookOf(to);
const lookOf = (model?: string) => deskFor(prefs.desk, modelOf(model)?.tools ?? 0);

const slide = (from: string, to: string, easing: string) =>
  [...document.querySelectorAll(THINGS)].map(el =>
    el.animate({ translate: [from, to] }, { duration: 230, easing, fill: "forwards" }),
  );

async function ended(all: Animation[]) {
  await Promise.allSettled(all.map(a => a.finished));
}
