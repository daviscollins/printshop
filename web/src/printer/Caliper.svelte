<script lang="ts">
  // Print progress, read off a caliper
  import Digits from "./Digits.svelte";

  let { percent }: { /** Nothing when the printer isn't printing. */ percent: number | null } = $props();
  const whole = $derived(Math.round(percent ?? 0));
  const metal = $props.id();

  const ticks = Array.from({ length: 101 }, (_, i) => ({
    length: i % 5 ? 7 : i % 10 ? 10 : 14,
    width: i % 10 ? 0.9 : 1.3,
  }));
</script>

<!-- The fixed jaw. The sliding one is its mirror image. Both kinds of measuring edge are at x = 34: the long blade
  below measures outsides, so its edge faces the other jaw. The short one on top measures insides, so its edge faces
  away, and the two cross when the caliper is closed. -->
{#snippet jaw()}
  <path
    d="M34 10.5q0-2 1.2-.4Q43 22 44 38q.3 6 4 12H34v96h-3q-1.5 0-2-1.4L17.5 111q-2.3-7-8-7H9q-5 0-5-5V40q0-5 5-5h25z"
    fill="url(#{metal})"
  />
  <path
    d="M35.5 10.6Q42.5 22 43.5 38q.3 6 3.7 11.5M29.5 144.4L18 111q-2.5-7.5-8.5-7.5H9Q4.5 103.5 4.5 99V40q0-4.5 4.5-4.5h25"
    fill="none"
    stroke="#fff"
    stroke-opacity=".26"
  />
  <path d="M34.5 11v24M33.5 51v94.5" stroke="#fff" stroke-opacity=".5" />
{/snippet}

<div class="cal" style:--p={(percent ?? 0) / 100} role="progressbar" aria-valuenow={whole} aria-label="Print progress">
  <div class="beam">
    <div class="scale">
      <svg viewBox="0 0 100 36" preserveAspectRatio="none">
        {#each ticks as tick, i}<path
            d="M{i} 0v{tick.length}"
            stroke={i % 10 ? "#4a453c" : "#2b2823"}
            stroke-width={tick.width}
            vector-effect="non-scaling-stroke"
          />{/each}
      </svg>
      {#each [20, 40, 60, 80, 100] as i}<b style:--i={i}>{i}</b>{/each}
    </div>
  </div>
  <svg class="jaw" viewBox="0 0 60 150" aria-hidden="true">
    <defs>
      <linearGradient id={metal} gradientUnits="userSpaceOnUse" x1="4" y1="0" x2="34" y2="0">
        <stop stop-color="#66696d" /><stop offset=".5" stop-color="#505356" /><stop offset="1" stop-color="#3f4245" />
      </linearGradient>
    </defs>
    {@render jaw()}
  </svg>
  <div class="slide">
    <svg viewBox="0 0 34 150" aria-hidden="true">
      <g transform="matrix(-1 0 0 1 68 0)">{@render jaw()}</g>
    </svg>
    <div class="body">
      <div class="lcd">
        {#if percent == null}<span class="t">Ready</span>{:else}<Digits value={whole} ghost={0.07} />%{/if}
      </div>
      <div class="dots"><i></i><i></i><i></i></div>
    </div>
  </div>
</div>
