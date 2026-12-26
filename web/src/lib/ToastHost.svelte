<script lang="ts">
  // The short message at the bottom of the page. A popover, so it's in front of an open card.
  import { toaster } from "./toast.svelte";

  let element: HTMLElement;

  // Whatever opened last is in front, so it opens again for every message
  $effect(() => {
    if (!toaster.count) return;
    element.hidePopover();
    element.showPopover();
  });
</script>

<div id="toast" popover="manual" role="status" class={{ on: toaster.showing }} bind:this={element}>{toaster.text}</div>
