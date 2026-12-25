<script lang="ts">
  // Shows the small copy at once. The full picture takes its place when it has arrived.
  import { onMount, untrack } from "svelte";
  import { fileUrl } from "../lib/api";
  import { stem } from "../lib/format";
  import type { ProjectFile } from "../types";
  import { shotUrl } from "./projects";

  let { file, onsize }: { file: ProjectFile; onsize: (width: number, height: number) => void } = $props();
  const { small, full } = untrack(() => ({
    small: file.shot?.small ? shotUrl(file.shot) : "",
    full: fileUrl(file.path),
  }));
  let src = $state(small || full);
  let failed = $state(false);
  let image = $state<HTMLImageElement>();

  onMount(() => {
    if (!small) return;
    const picture = new Image();
    picture.src = full;
    picture.decode().then(
      () => (src = full),
      () => {},
    ); // the small one stays
  });
</script>

{#if failed}
  <p>That picture couldn't be opened.</p>
{:else}
  <img
    {src}
    alt={stem(file.name)}
    draggable="false"
    bind:this={image}
    onload={() => image && onsize(image.naturalWidth, image.naturalHeight)}
    onerror={() => (failed = true)}
  />
{/if}
