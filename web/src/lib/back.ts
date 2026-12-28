// Lets the Back button, or swiping back on a phone, close whatever is open over the page.
// Everything that's open has one entry in the browser's history, and closing it any other way takes that entry out.

interface Layer {
  /** Closes it without asking. */
  close: () => void;
  /** Says no while there's something to save. */
  mayClose?: () => boolean;
}

const layers: { layer: Layer; url: string }[] = [];
/** Steps back that this file took itself, which shouldn't close anything. */
let ownSteps = 0;

const isEntry = () => !!history.state?.layer;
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

/** Call when it has closed, however that happened. */
export function left(layer: Layer) {
  const i = layers.findIndex(l => l.layer === layer);
  if (i < 0) return; // Back closed it
  layers.splice(i, 1);
  ownSteps++;
  history.back();
}

addEventListener("popstate", () => {
  const top = layers.at(-1);
  if (ownSteps) {
    ownSteps--;
    // Something else may have opened before the step was taken, and the step can go past its entry
    if (top && (history.state?.layer ?? 0) < layers.length) push(top.url);
    else if (top) history.replaceState({ layer: layers.length }, "", top.url);
  } else if (!top) {
    // Forward, to something that was closed
    if (isEntry()) {
      ownSteps++;
      history.back();
    }
  } else if (top.layer.mayClose?.() === false) {
    push(top.url);
  } else {
    layers.pop();
    // Leaving a text field is what saves it
    if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
    top.layer.close();
  }
});
