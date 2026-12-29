<script lang="ts">
  // The filament a file was sliced for, and whether it's in the library
  import SpoolArt from "../filament/SpoolArt.svelte";
  import { grams, listed } from "../lib/format";
  import { shop } from "../store.svelte";
  import type { FileFilament } from "../types";

  let { filaments }: { filaments: FileFilament[] } = $props();

  /** As the spool that matches it looks on the shelf, or else in the file's color. */
  const drawn = (f: FileFilament) =>
    shop.data?.spools.find(s => s.id === f.have?.id) ?? { hex: f.hex ? [f.hex] : [], line: f.line, clear: f.clear };
</script>

<div class="fils">
  {#each filaments as f}
    <div class="fil">
      <SpoolArt look={drawn(f)} full={1} />
      <div>
        {f.line}
        {#if !f.have}<small class="warn">You don't have this color</small>
        {:else if f.have.ordered}<small>On the way</small>
        {:else}<small>{listed(f.have.color, grams(f.have.left) + " left", f.have.loaded)}</small>{/if}
      </div>
    </div>
  {/each}
</div>
