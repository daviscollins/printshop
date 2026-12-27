<script lang="ts">
  // One spool behind the window of an AMS
  import type { Slot } from "../types";

  let { slot, x, y, w, h }: { slot?: Slot; x: number; y: number; w: number; h: number } = $props();
  const id = $props.id();
  const colors = $derived(slot?.loaded ? slot.hex : []);
</script>

{#if colors.length}
  <defs>
    <linearGradient {id} x2="0" y2="1">
      {#each colors as color, i}<stop
          offset={colors.length > 1 ? i / (colors.length - 1) : 0}
          stop-color={color}
        />{/each}
    </linearGradient>
  </defs>
  <rect x={x - 3} y={y - 4} width="4" height={h + 8} rx="2" fill="#aab3bd" opacity=".55" />
  <rect x={x + w - 1} y={y - 4} width="4" height={h + 8} rx="2" fill="#aab3bd" opacity=".55" />
  <rect {x} {y} width={w} height={h} rx="3" fill="url(#{id})" />
  <rect {x} y={y + h * 0.16} width={w} height={h * 0.13} fill="#fff" opacity=".34" />
  <rect {x} y={y + h * 0.7} width={w} height={h * 0.3} rx="3" fill="#000" opacity=".22" />
{:else}
  <rect {x} y={y + h * 0.3} width={w} height={h * 0.5} rx="3" fill="#0009" />
{/if}
