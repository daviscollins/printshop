<script lang="ts">
  // Print progress, read off a caliper
  import Digits from "./Digits.svelte";

  let { percent }: { /** Nothing when the printer isn't printing. */ percent: number | null } = $props();
  const whole = $derived(Math.round(percent ?? 0));
  const steel = $props.id();

  const ticks = Array.from({ length: 51 }, (_, i) => ({ at: i * 2, length: i % 5 ? 7 : 12 }));
</script>

<!-- One jaw, with its measuring edge at x = 34. The other is its mirror image, so they meet when it's closed. -->
{#snippet jaw(id: string)}
  <defs>
    <linearGradient {id} gradientUnits="userSpaceOnUse" x1="6" y1="0" x2="34" y2="0">
      <stop stop-color="#7f8a96" /><stop offset=".3" stop-color="#c9d0d7" /><stop offset="1" stop-color="#a3adb8" />
    </linearGradient>
  </defs>
  <path d="M34 14v131h-4q-1.5 0-2.2-1.6L15 112q-2-5-6-8t-4-8V45q0-6 6-6h8q5 0 6.5-5L31 14z" fill="url(#{id})" />
  <!-- the ground edges -->
  <path d="M34 14v131h-2.5V14z" fill="#fff" fill-opacity=".75" />
{/snippet}

<div class="cal" style:--p={(percent ?? 0) / 100} role="progressbar" aria-valuenow={whole} aria-label="Print progress">
  <div class="beam"></div>
  <div class="scale">
    <svg viewBox="0 0 100 36" preserveAspectRatio="none">
      {#each ticks as { at, length }}<path
          class={{ fine: at % 10 }}
          d="M{at} 0v{length}"
          vector-effect="non-scaling-stroke"
        />{/each}
    </svg>
    {#each [20, 40, 60, 80, 100] as i}<b style:--i={i}>{i}</b>{/each}
  </div>
  <svg class="jaw" viewBox="0 0 34 150" aria-hidden="true">{@render jaw(`${steel}-a`)}</svg>
  <div class="slide">
    <svg class="jaw" viewBox="0 0 34 150" aria-hidden="true">{@render jaw(`${steel}-b`)}</svg>
    <div class="body">
      <div class="lcd">
        {#if percent == null}<span class="t">Ready</span>{:else}<Digits value={whole} ghost={0.05} />%{/if}
      </div>
      <div class="dots"><i></i><i></i><i></i></div>
    </div>
  </div>
</div>
