<script lang="ts">
  // A counter's wheels, showing grams. The zeros in front are dimmed.
  import { grams } from "../lib/format";

  let { value }: { value: number } = $props();
  const text = $derived(String(Math.round(value)));
  const digits = $derived([...text.padStart(5, "0")]);
</script>

<div class="odo" role="img" aria-label="{grams(value)} used">
  {#each digits as digit, i (i)}<span class={{ z: i < digits.length - text.length }}>{digit}</span>{/each}
</div>
