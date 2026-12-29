<script lang="ts">
  import { GUEST } from "../lib/browser";
  import Bookmark from "./Bookmark.svelte";
  import { FavoriteMark, type FavoriteTarget } from "./favorite.svelte";

  let { on, target }: { on: boolean; target: FavoriteTarget } = $props();
  const mark = new FavoriteMark(
    () => on,
    () => target,
  );
</script>

<!-- Favorites are the owner's -->
{#if !GUEST}
  <button
    class={["bm", mark.saving && "pop"]}
    aria-pressed={mark.shown}
    aria-label="Favorite"
    title={mark.shown ? "Remove from favorites" : "Add to favorites"}
    onclick={mark.toggle}
  >
    <Bookmark kind={mark.shown ? "filled" : "outline"} />
  </button>
{/if}
