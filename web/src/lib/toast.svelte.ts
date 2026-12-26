/** The short message at the bottom of the page. */
class Toast {
  text = $state("");
  showing = $state(false);
  /** How many there have been. */
  count = $state(0);
  #timer: ReturnType<typeof setTimeout> | undefined;

  show(text: string) {
    this.text = text;
    this.showing = true;
    this.count++;
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => (this.showing = false), 2600);
  }
}

export const toaster = new Toast();
export const toast = (text: string) => toaster.show(text);
