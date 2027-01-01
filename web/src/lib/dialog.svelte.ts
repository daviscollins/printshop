// The one shared dialog. Any component can be opened in it as a card, and one that's opened from another can go on top
// of it: closing it then leads back.
import { flushSync, type Component, type ComponentProps } from "svelte";
import { tabUrl } from "./address";
import { entered, left, type Layer } from "./back";

interface Options {
  /** "wide" for a project, "one" for a wide card with a single column. */
  size?: "" | "wide" | "wide one";
  onclose?: () => void;
  /** The address while it's open, for cards that can be linked to. */
  url?: string;
  /** There's nothing in it to lose if the page reloads. */
  onlyShows?: boolean;
  /** On a wide screen the card opens beside this. */
  beside?: HTMLElement | null;
  /** It goes on top of the card that's open, instead of taking its place. */
  over?: boolean;
  /** What it's about, to find it again under others. */
  about?: string;
}

/** Asked at the bottom of the open card. */
interface Question {
  text: string;
  yes: string;
  no: string;
  act: () => void;
  /** Nothing is lost by saying yes, so that's the button that stands out. */
  harmless?: boolean;
}

interface Card extends Options {
  component: Component<any>;
  props: object;
  /** What Back closes it by. */
  layer: Layer;
  /** How far it was scrolled when another went on top. */
  top?: number;
}

class Dialog {
  card = $state.raw<Card | null>(null);
  /** Something was typed into the open card and not saved. */
  dirty = false;
  question = $state.raw<Question | null>(null);
  /** Set by DialogHost.svelte. */
  element: HTMLDialogElement | undefined;
  #anchor: HTMLElement | null = null;
  /** The cards below the one that shows, the nearest last. */
  #under: Card[] = [];

  #anchorTo(el: HTMLElement | null) {
    this.#anchor?.style.removeProperty("anchor-name");
    el?.style.setProperty("anchor-name", "--card");
    this.#anchor = el;
  }

  get isOpen() {
    return !!this.element?.open;
  }

  /** Opens a card, in place of the one that's open if there is one and it doesn't go `over` that. */
  open<C extends Component<any>>(component: C, props: ComponentProps<C>, options: Options = {}) {
    const before = this.card;
    const over = !!options.over && !!before && this.isOpen;
    if (over) this.#under.push(Object.assign(before, { top: this.element!.scrollTop }));
    else before?.onclose?.();
    this.dirty = false;
    this.question = null;
    this.#anchorTo(options.beside ?? null);
    const layer = (!over && before?.layer) || { close: this.close, mayClose: () => this.mayClose() };
    flushSync(() => (this.card = { component, props, layer, ...options }));
    entered(layer, options.url ?? tabUrl(location.pathname));
    if (!this.isOpen) return this.show();
    this.element!.scrollTop = 0;
    if (over) this.#focusTitle();
  }

  /** What was focused is gone, and the browser only looks for something else when a dialog opens. */
  #focusTitle() {
    this.element?.querySelector<HTMLElement>("#dt")?.focus({ preventScroll: true });
  }

  /** What the card that shows is about has another name now. */
  renamed(about: string, url: string) {
    if (!this.card) return;
    this.card.about = about;
    entered(this.card.layer, url);
  }

  /** On a partly folded phone the card sits on its own half of the screen, so it isn't modal there. */
  show() {
    if (document.documentElement.dataset.pose) this.element?.show();
    else this.element?.showModal();
  }

  /** Closes the card, which leads back to the one it was opened from. */
  close = () => (this.#under.length ? this.#uncover(1) : this.element?.close());

  closeAll = () => this.element?.close();

  /** Goes back to the card about this, if it's under the one that shows. */
  backTo(about: string) {
    const at = this.#under.findLastIndex(card => card.about === about);
    if (at >= 0) this.#uncover(this.#under.length - at);
    return at >= 0;
  }

  #uncover(count: number) {
    const closed = [this.card!];
    for (let i = 1; i < count; i++) closed.push(this.#under.pop()!);
    const card = this.#under.pop()!;
    this.dirty = false;
    this.question = null;
    this.#anchorTo(null);
    for (const { onclose } of closed) onclose?.();
    flushSync(() => (this.card = card));
    // Unless it had nothing left to show, and closed too
    if (this.card === card) {
      this.element!.scrollTop = card.top ?? 0;
      this.#focusTitle();
    }
    left(...closed.map(c => c.layer));
  }

  /** Whether it can close without losing anything. If not, the card asks first. */
  mayClose() {
    this.question = this.dirty
      ? { text: "You have unsaved changes.", yes: "Discard them", no: "Keep editing", act: this.close }
      : null;
    return !this.dirty;
  }

  /** Asks before something that can't be undone. It's asked away from the button, so a double-click can't answer it. */
  confirm(text: string, yes: string, act: () => void, no = "Keep it") {
    this.question = { text, yes, no, act };
  }

  /** Asks before something that's fine, but good to know more about first. */
  ask(text: string, yes: string, act: () => void) {
    this.question = { text, yes, no: "Not now", act, harmless: true };
  }

  /** For ways to close it that are easy to do by accident. */
  dismiss = () => {
    if (this.mayClose()) this.close();
  };

  get isOver() {
    return this.#under.length > 0;
  }

  /** Changes between modal and not when the phone is folded. The card keeps its place and what's typed in it. */
  reopen() {
    const el = this.element;
    if (!el?.open) return;
    const top = el.scrollTop;
    const focused = document.activeElement;
    el.close();
    this.show();
    el.scrollTop = top;
    if (focused instanceof HTMLElement && el.contains(focused)) focused.focus({ preventScroll: true });
  }

  /** The browser sends "close" a moment after the dialog closed. */
  closed() {
    if (this.isOpen) return; // it was only reopened, or another card has opened since
    const cards = [this.card, ...this.#under.splice(0).reverse()].filter(card => card !== null);
    this.card = null;
    this.dirty = false;
    this.question = null;
    left(...cards.map(card => card.layer));
    this.#anchorTo(null);
    for (const card of cards) card.onclose?.();
  }
}

export const dialog = new Dialog();
