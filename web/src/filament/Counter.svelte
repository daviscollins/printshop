<script lang="ts">
  // The counter that hangs beside the search: how much filament was used. Pressing it opens the usage.
  import { day } from "../lib/format";
  import Odometer from "./Odometer.svelte";
  import { loadUsage, openUsage, used } from "./used.svelte";

  /** `rev` changes when something may have been used. */
  let { rev }: { rev: number } = $props();
  $effect(() => {
    void rev;
    loadUsage();
  });
  const lines = $derived(used.usage?.lines ?? []);
  const total = $derived(lines.reduce((sum, line) => sum + line.grams, 0));
</script>

<button
  id="counter"
  class={["mtr", { off: used.open }]}
  aria-haspopup="dialog"
  onclick={e => openUsage(e.currentTarget.querySelector<HTMLElement>(".odo"))}
>
  <Odometer value={total} />
  <span>Grams used{used.usage?.since ? ` since ${day(used.usage.since)}` : ""}</span>
</button>
