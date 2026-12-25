<script lang="ts">
  // Seven-segment digits, like the ones on a caliper
  let { value, ghost }: { value: number; /** How visible the unlit segments are. */ ghost: number } = $props();

  const SEGMENTS = {
    a: "M2 0h7l-1.6 2H3.6z",
    b: "M9.6.8L8 2.6v4.6l1.6 1.2z",
    c: "M9.6 17.2L8 15.4v-4.6l1.6-1.2z",
    d: "M2 18h7l-1.6-2H3.6z",
    e: "M1.4 17.2L3 15.4v-4.6L1.4 9.6z",
    f: "M1.4.8l1.6 1.8v4.6L1.4 8.4z",
    g: "M2.4 9l1.2-1h3.8l1.2 1-1.2 1H3.6z",
  };
  const LIT = ["abcdef", "bc", "abged", "abgcd", "fgbc", "afgcd", "afgedc", "abc", "abcdefg", "abcdfg"];
  const WIDTH = 12.5;
  const digits = $derived([...String(value)]);
</script>

<svg class="seg" viewBox="0 0 {digits.length * WIDTH} 18" aria-hidden="true">
  <g fill="currentColor" transform="skewX(-5) translate(1.4 0)">
    {#each digits as digit, i}
      <g transform="translate({i * WIDTH} 0)">
        {#each Object.entries(SEGMENTS) as [name, d] (name)}<path
            {d}
            opacity={LIT[+digit]?.includes(name) ? 1 : ghost}
          />{/each}
      </g>
    {/each}
  </g>
</svg>
