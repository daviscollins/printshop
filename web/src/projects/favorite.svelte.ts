import { post } from "../lib/api";
import { attempt, loadProjects } from "../store.svelte";

export type FavoriteTarget = { project: string } | { path: string };

/** Marks something as a favorite. It changes at once, and goes back if it couldn't be saved. */
export class FavoriteMark {
  saving = $state(false);
  readonly #on: () => boolean;
  readonly #target: () => FavoriteTarget;

  constructor(on: () => boolean, target: () => FavoriteTarget) {
    this.#on = on;
    this.#target = target;
  }

  get shown() {
    return this.saving ? !this.#on() : this.#on();
  }

  toggle = () =>
    attempt(async () => {
      if (this.saving) return;
      const want = !this.#on();
      this.saving = true;
      try {
        await post("/api/project/favorite", { ...this.#target(), on: want });
        await loadProjects(() => (this.saving = false));
        return want ? "Added to favorites" : "Removed from favorites";
      } finally {
        this.saving = false;
      }
    });
}
