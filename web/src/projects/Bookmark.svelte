<script lang="ts">
  // The mark of a favorite. The same ribbon everywhere: an outline to press, filled in, or as cloth over an edge.
  interface Props {
    kind: "outline" | "filled" | "cloth";
    /** It's the only thing that says so here. */
    label?: boolean;
  }
  let { kind, label = false }: Props = $props();
  const id = $props.id();
  // Both are the same shape: 12 wide, 17.5 long, notched by 4.5
  const FLAT = "M1 1h12v17.5L7 14 1 18.5z";
  const TAIL = "M2 2h18v26.25L11 21.5 2 28.25z";
</script>

{#if kind === "cloth"}
  <svg class="cloth" viewBox="0 0 24 32" role="img" aria-label="Favorite">
    <defs>
      <!-- lit where it bends over the edge, in shade right under that, then hanging straight -->
      <linearGradient id="{id}-hang" x2="0" y2="1">
        <stop offset="0" stop-color="#ffe597" />
        <stop offset=".1" stop-color="#fbcb4c" />
        <stop offset=".17" stop-color="#d79a1b" />
        <stop offset=".3" stop-color="#eeb32b" />
        <stop offset=".7" stop-color="#f2b92f" />
        <stop offset="1" stop-color="#e8ad25" />
      </linearGradient>
      <!-- and a little hollow across -->
      <linearGradient id="{id}-weave">
        <stop offset="0" stop-color="#7a4f00" stop-opacity=".16" />
        <stop offset=".3" stop-color="#fff" stop-opacity=".12" />
        <stop offset="1" stop-color="#7a4f00" stop-opacity=".2" />
      </linearGradient>
    </defs>
    <!-- its shadow, soft enough without a filter, which would have to be redone as the drawer moves -->
    <g transform="translate(.7 1.9)" fill="#14233a" stroke="#14233a" stroke-linejoin="round" opacity=".5">
      <path d={TAIL} opacity=".08" stroke-width="5" />
      <path d={TAIL} opacity=".1" stroke-width="3.4" />
      <path d={TAIL} opacity=".14" stroke-width="1.8" />
      <path d={TAIL} opacity=".22" stroke-width=".4" />
    </g>
    <path d={TAIL} fill="url(#{id}-hang)" />
    <path d={TAIL} fill="url(#{id}-weave)" stroke="#94650a" stroke-opacity=".6" stroke-width=".6" />
  </svg>
{:else}
  <svg
    class={["mark", kind]}
    viewBox="0 0 14 19.5"
    role={label ? "img" : undefined}
    aria-label={label ? "Favorite" : undefined}
    aria-hidden={!label}
  >
    <path d={FLAT} />
  </svg>
{/if}
