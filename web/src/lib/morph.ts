// View transitions: something slides or grows into its new place while the page changes around it.
import { flushSync } from "svelte";
import { reducedMotion } from "./browser";

export const canMorph = () => !reducedMotion.matches && !!document.startViewTransition && !document.hidden;

/** Changes the page, and makes `from` turn into whatever `to` finds afterwards. */
export function morph(from: HTMLElement | null | undefined, to: () => HTMLElement | null, change: () => void) {
  if (!from || !canMorph()) return change();
  from.style.viewTransitionName = "lift";
  let target: HTMLElement | null = null;
  const transition = document.startViewTransition(() => {
    from.style.viewTransitionName = "";
    flushSync(change);
    target = to();
    if (target) target.style.viewTransitionName = "lift";
  });
  transition.ready.catch(() => {}); // skipped, for example because another one started
  transition.finished.finally(() => {
    if (target) target.style.viewTransitionName = "";
  });
}

/** Changes a list, and lets what's in view slide to its new place. `find` returns each item's name and element. */
export function shuffle(find: () => [name: string, el: HTMLElement][], change: () => void) {
  if (!canMorph()) return change();
  const named = new Set<HTMLElement>();
  const nameVisible = () => {
    const visible = find().filter(([, el]) => {
      const box = el.getBoundingClientRect();
      return box.bottom > 0 && box.top < innerHeight;
    });
    for (const [name, el] of visible.slice(0, 14)) {
      // more than this gets slow
      el.style.viewTransitionName = name;
      named.add(el);
    }
  };
  nameVisible();
  const transition = document.startViewTransition(() => {
    flushSync(change);
    for (const el of named) el.style.viewTransitionName = "";
    nameVisible();
  });
  transition.ready.catch(() => {});
  transition.finished.finally(() => {
    for (const el of named) el.style.viewTransitionName = "";
  });
}
