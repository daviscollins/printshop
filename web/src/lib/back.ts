// Lets the Back button, or swiping back on a phone, close whatever is open over the page.
// Everything that's open has one entry in the browser's history, and closing it any other way takes that entry out.

export interface Layer {
  /** Closes it without asking. */
  close: () => void;
  /** Says no while there's something to save. */
  mayClose?: () => boolean;
}

const layers: { layer: Layer; url: string }[] = [];
/** This file is taking steps back itself, which shouldn't close anything. */
let stepping = false;

/** Each entry says how many things were open with it. */
const push = (url: string) => history.pushState({ layer: layers.length }, "", url);

/** Call when something opens, or shows something else. The address changes to `url` while it's open. */
export function entered(layer: Layer, url = location.pathname) {
  const open = layers.find(l => l.layer === layer);
  if (open) {
    open.url = url;
    history.replaceState(history.state, "", url);
  } else {
    layers.push({ layer, url });
    push(url);
  }
}

/** Call when it has closed, or several have, however that happened. */
export function left(...closed: Layer[]) {
  let steps = 0;
  for (const layer of closed) {
    const i = layers.findIndex(l => l.layer === layer);
    if (i < 0) continue; // Back closed it
    layers.splice(i, 1);
    steps++;
  }
  if (steps) stepBack(steps);
}

/** One at a time: the browser can lose a step that's asked for during another. What's missing is made up after it. */
function stepBack(steps: number) {
  if (stepping) return;
  stepping = true;
  history.go(-steps);
}

addEventListener("popstate", () => {
  const top = layers.at(-1);
  const extra = (history.state?.layer ?? 0) - layers.length;
  if (stepping) {
    stepping = false;
    // Something else may have closed since, or opened before the step was taken, which can go past its entry
    if (extra > 0) stepBack(extra);
    else if (top && extra < 0) push(top.url);
    else if (top) history.replaceState({ layer: layers.length }, "", top.url);
  } else if (extra > 0) {
    stepBack(extra); // it was Forward, to something that was closed
  } else if (!top) {
    return;
  } else if (top.layer.mayClose?.() === false) {
    push(top.url);
  } else {
    layers.pop();
    // Leaving a text field is what saves it
    if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
    top.layer.close();
  }
});
