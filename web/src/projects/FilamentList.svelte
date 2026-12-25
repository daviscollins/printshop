<script lang="ts">
  // The filament a file was sliced for, and whether it's in the library
  import SpoolArt from "../filament/SpoolArt.svelte";
  import { grams, listed } from "../lib/format";
  import type { FileFilament } from "../types";

  let { filaments }: { filaments: FileFilament[] } = $props();
</script>

<div class="fils">
  {#each filaments as f}
    <div class="fil">
      <SpoolArt look={{ hex: f.hex ? [f.hex] : [], line: f.line, clear: f.clear }} full={1} />
      <div>
        {f.line}
        {#if !f.have}<small class="warn">You don't have this color</small>
        {:else if f.have.ordered}<small>On the way</small>
        {:else}<small>{listed(f.have.color, grams(f.have.left) + " left", f.have.loaded)}</small>{/if}
      </div>
    </div>
  {/each}
</div>
