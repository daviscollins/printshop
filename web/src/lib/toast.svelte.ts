/** The short message at the bottom of the page. */
class Toast {
  text = $state("");
  showing = $state(false);
  #timer: ReturnType<typeof setTimeout> | undefined;

  show(text: string) {
    this.text = text;
    this.showing = true;
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => (this.showing = false), 2600);
  }
}

export const toaster = new Toast();
export const toast = (text: string) => toaster.show(text);
