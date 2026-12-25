// The one shared dialog. Any component can be opened in it as a card.
import { flushSync, type Component, type ComponentProps } from "svelte";
import { tabUrl } from "./address";
import { entered, left } from "./back";

interface Options {
  /** "wide" for a project, "one" for a wide card with a single column. */
  size?: "" | "wide" | "wide one";
  onclose?: () => void;
  /** The address while it's open, for cards that can be linked to. */
  url?: string;
  /** On a wide screen the card opens beside this. */
  beside?: HTMLElement | null;
}

interface Card extends Options {
  component: Component<any>;
  props: object;
}

class Dialog {
  card = $state.raw<Card | null>(null);
  /** Something was typed into the open card and not saved. */
  dirty = false;
  /** Asking whether to throw away what was typed. */
  asking = $state(false);
  /** Set by DialogHost.svelte. */
  element: HTMLDialogElement | undefined;
  #anchor: HTMLElement | null = null;

  #anchorTo(el: HTMLElement | null) {
    this.#anchor?.style.removeProperty("anchor-name");
    el?.style.setProperty("anchor-name", "--card");
    this.#anchor = el;
  }

  get isOpen() {
    return !!this.element?.open;
  }

  /** Opens a card, in place of the one that's open if there is one. */
  open<C extends Component<any>>(component: C, props: ComponentProps<C>, options: Options = {}) {
    this.card?.onclose?.();
    this.dirty = this.asking = false;
    this.#anchorTo(options.beside ?? null);
    flushSync(() => (this.card = { component, props, ...options }));
    entered(this, options.url ?? tabUrl(location.pathname));
    if (this.isOpen) this.element!.scrollTop = 0;
    else this.show();
  }

  /** On a partly folded phone the card sits on its own half of the screen, so it isn't modal there. */
  show() {
    if (document.documentElement.dataset.pose) this.element?.show();
    else this.element?.showModal();
  }

  close = () => this.element?.close();

  /** Whether it can close without losing anything. If not, the card asks first. */
  mayClose() {
    this.asking = this.dirty;
    return !this.dirty;
  }

  /** For ways to close it that are easy to do by accident. */
  dismiss = () => {
    if (this.mayClose()) this.close();
  };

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
    const card = this.card;
    this.card = null;
    this.dirty = this.asking = false;
    left(this);
    this.#anchorTo(null);
    card?.onclose?.();
  }
}

export const dialog = new Dialog();
