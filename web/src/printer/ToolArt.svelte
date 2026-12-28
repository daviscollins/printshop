<script lang="ts">
  // A dock of the tool rack with its tool hanging in it, taken out while it's on the head. Bare without one.
  import type { Tool } from "../types";

  let { tool, filament }: { tool: Tool; filament?: string } = $props();
  const there = $derived(tool.state === "head" || tool.state === "rack");
</script>

<svg class={["tool", tool.state === "head" && "out"]} viewBox="0 0 28 40" width="28" height="40" aria-hidden="true">
  {#if there}
    {#if filament}<path class="strand" d="M14 -12V12" style:stroke={filament} />{/if}
    <g class="hung">
      <rect class="shell" x="5" y="6" width="18" height="16" rx="3" />
      <path class="rim" d="M8 6.5h12" />
      <circle class="fan" cx="14" cy="14.5" r="4.8" />
      <circle class="hub" cx="14" cy="14.5" r="1.5" />
      {#if tool.kind === "cut"}<path class="tip" d="M12 22h4v6l-4 3z" />
      {:else if tool.kind !== "other"}
        <rect class="block" x="9.5" y="22" width="9" height="3.6" rx="0.8" />
        <path class="tip" d="M11 25.6h6l-2.2 4.6h-1.6z" />
      {/if}
    </g>
  {/if}
  <path class="dock" d="M3 1h22v3.4a1 1 0 0 1-1 1h-2.6V3.8H6.6v1.6H4a1 1 0 0 1-1-1z" />
</svg>
