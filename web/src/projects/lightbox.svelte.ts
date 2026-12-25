// Photos and videos, held up over the desk. Lightbox.svelte draws it.
import { entered, left } from "../lib/back";
import type { ProjectFile } from "../types";

class Lightbox {
  files = $state.raw<ProjectFile[]>([]);
  at = $state(0);
  /** Set by Lightbox.svelte. */
  element: HTMLDialogElement | undefined;

  open(files: ProjectFile[], path: string) {
    this.files = files;
    this.at = Math.max(
      0,
      files.findIndex(f => f.path === path),
    );
    if (!this.element?.open) this.element?.showModal();
    entered(this);
  }

  /** Moves to the next or the one before, and around at the ends. */
  step(by: number) {
    if (this.files.length > 1) this.at = (this.at + by + this.files.length) % this.files.length;
  }

  close = () => this.element?.close();

  /** The browser sends "close" a moment after it closed. */
  closed() {
    if (this.element?.open) return; // it was only lifted
    this.files = [];
    left(this);
  }

  /** Puts it back on top after another dialog was opened. */
  lift() {
    if (!this.element?.open) return;
    this.element.close();
    this.element.showModal();
  }
}

export const lightbox = new Lightbox();
