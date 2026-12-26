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

<div class="cal" style:--p={(percent ?? 0) / 100} role="progressbar" aria-valuenow={whole} aria-label="Print progress">
  <div class="beam">
    <div class="scale">
      <svg viewBox="0 0 100 36" preserveAspectRatio="none">
        {#each ticks as tick, i}<path
            d="M{i} 0v{tick.length}"
            stroke="#2b2823"
            stroke-width={tick.width}
            vector-effect="non-scaling-stroke"
          />{/each}
      </svg>
      {#each [20, 40, 60, 80, 100] as i}<b style:--i={i}>{i}</b>{/each}
    </div>
  </div>
  <svg class="jaw" viewBox="0 0 60 150" aria-hidden="true">
    <defs>
      <linearGradient id={metal} x2="1">
        <stop stop-color="#6a6c6f" /><stop offset=".55" stop-color="#434547" /><stop offset="1" stop-color="#28292b" />
      </linearGradient>
    </defs>
    <path d="M6 36h28V8l-7 14-5 14H6z" fill="url(#{metal})" /><path
      d="M4 34h30v68l-1 44-7-20-6-24H9q-5 0-5-6z"
      fill="url(#{metal})"
    />
    <path d="M4.5 40q0-5.5 5-5.5h24" fill="none" stroke="#fff" stroke-opacity=".35" /><path
      d="M33.5 36v108"
      stroke="#fff"
      stroke-opacity=".4"
    />
  </svg>
  <div class="slide">
    <svg viewBox="0 0 34 150" aria-hidden="true">
      <path d="M34 34V22l-7-14v28h7z" transform="translate(8 0)" fill="#4a4c4e" /><path
        d="M34 34h40v62H54l-10 12-7 38-3-44z"
        fill="url(#{metal})"
      />
      <path d="M34.5 36v66l2 38" fill="none" stroke="#fff" stroke-opacity=".28" />
    </svg>
    <div class="body">
      <div class="lcd">
        {#if percent == null}<span class="t">Ready</span>{:else}<Digits value={whole} ghost={0.07} />%{/if}
      </div>
      <div class="dots"><i></i><i></i><i></i></div>
    </div>
  </div>
</div>
