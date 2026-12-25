<script lang="ts">
  // A slim LED bar on a jointed arm. Its light goes out with the page's lamp: see .lit in desk.css.
  let { width, scale = 1 }: { width: number; scale?: number } = $props();

  /** The bar's own size, before scaling. Everything is drawn 64 high. */
  const long = $derived(width / scale);
  const middle = $derived(long / 2);
  const elbow = $derived(middle + long * 0.36 + 34);
  const arm = $derived(`M${middle} 21L${elbow} 9`);
  const upperArm = $derived(`M${elbow} 9L${elbow + 74} -34`);
</script>

<svg viewBox="0 0 {long} 64" aria-hidden="true">
  <defs>
    <linearGradient id="lamp-metal" x2="0" y2="1">
      <stop stop-color="#77797c" /><stop offset=".16" stop-color="#3c3d3f" /><stop
        offset=".6"
        stop-color="#1b1b1c"
      /><stop offset="1" stop-color="#0b0b0b" />
    </linearGradient>
    <radialGradient id="lamp-joint" cx=".38" cy=".3">
      <stop stop-color="#d3d6d9" /><stop offset=".45" stop-color="#777a7e" /><stop offset="1" stop-color="#242526" />
    </radialGradient>
  </defs>
  <g class="arm">
    {#each [upperArm, arm] as path (path)}
      <path d={path} stroke="#0a0a0a" stroke-width="10" />
      <path d={path} stroke="#5c5f63" stroke-width="7" />
      <path d={path} stroke="#c3c7cb" stroke-width="1.6" transform="translate(0 -1.7)" />
    {/each}
  </g>
  <circle cx={elbow} cy="9" r="8.5" fill="url(#lamp-joint)" stroke="#0a0a0a" />
  <circle cx={elbow} cy="9" r="2.6" fill="#1a1b1c" />
  <path d="M{middle - 13} 31l4-11h18l4 11z" fill="url(#lamp-metal)" stroke="#0a0a0a" />
  <circle cx={middle} cy="21" r="6.5" fill="url(#lamp-joint)" stroke="#0a0a0a" />

  <rect y="29" width={long} height="17" rx="4" fill="url(#lamp-metal)" />
  <path d="M9 30v15M{long - 9} 30v15" stroke="#000" stroke-opacity=".6" />
  <circle class="standby" cx={long - 20} cy="38" r="2" />

  <path d="M12 46H{long - 12}l-4 7H16z" fill="#6d6a63" />
  <g class="lit">
    <path d="M12 46H{long - 12}l-4 7H16z" fill="#ffe7b0" />
    <path
      d="M22 49.5H{long - 21}"
      stroke="#fffef6"
      stroke-width="4.5"
      stroke-linecap="round"
      stroke-dasharray=".1 11"
    />
  </g>
</svg>
