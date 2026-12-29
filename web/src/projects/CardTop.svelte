<script lang="ts">
  // The top of a project's card. The bar with its name, the bookmark and Close stays; the rest scrolls away under it.
  import type { Snippet } from "svelte";
  import type { Attachment } from "svelte/attachments";
  import CloseButton from "../lib/CloseButton.svelte";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import type { Saver } from "../lib/save.svelte";
  import type { FavoriteTarget } from "./favorite.svelte";
  import FavoriteButton from "./FavoriteButton.svelte";

  interface Props {
    favorite: boolean;
    target: FavoriteTarget;
    saver?: Saver;
    title: Snippet;
    picture: Snippet;
    /** What's said under the title. */
    children: Snippet;
  }
  let { favorite, target, saver, title, picture, children }: Props = $props();

  let bar: HTMLElement;
  let stuck = $state(false);
  /** The content below has reached the bar. */
  const watch: Attachment<HTMLElement> = end => {
    const observer = new IntersectionObserver(
      ([e]) => (stuck = !e.isIntersecting && e.boundingClientRect.top < (e.rootBounds?.bottom ?? 0)),
      { root: end.closest("dialog"), rootMargin: `-${bar.offsetHeight + 4}px 0px 0px` },
    );
    observer.observe(end);
    return () => observer.disconnect();
  };
</script>

<div class={["ctop", { stuck }]} bind:this={bar}>
  <div class="ttl">{@render title()}</div>
  <FavoriteButton on={favorite} {target} />
  <CloseButton />
  {#if saver}<ErrorLine {saver} />{/if}
</div>
<div class="about" id="pcover">
  {@render picture()}
  <div>{@render children()}</div>
</div>
<i class="aend" {@attach watch}></i>
