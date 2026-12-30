<script lang="ts">
  // The fill of a roll in an equipment drawing, seen from the side
  let { id, colors, split }: { id: string; colors: string[]; split?: boolean } = $props();
</script>

{#if split && colors.length === 2}
  <pattern {id} width="6" height="6" patternUnits="userSpaceOnUse">
    {#each colors as color, i (i)}<rect x={i * 3} width="3" height="6" fill={color} />{/each}
  </pattern>
{:else}
  <linearGradient {id} x2="0" y2="1">
    {#each colors as color, i (i)}<stop
        offset={colors.length > 1 ? i / (colors.length - 1) : 0}
        stop-color={color}
      />{/each}
  </linearGradient>
{/if}
