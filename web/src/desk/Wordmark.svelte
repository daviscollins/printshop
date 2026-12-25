<script lang="ts">
  // The wordmark: the p is a spool, like the app icon, and one strand comes off it and writes the rest,
  // in the colors that are in the printer.
  import { replay } from "../lib/browser";
  import { brightness, isHex, saturation } from "../lib/color";
  import { shop } from "../store.svelte";

  const DEFAULT = ["#ffd24d", "#ff8a3d", "#37b7c0"];
  const STEM = "M10 42V88";
  const TEE = "M136 26H161";
  const STRAND =
    "M31 65C46 66 58 52 63 31C64 26 69 26 68 31C68 35 74 35 79 33C80 44 74 60 83 60C91 60 95 42 98 28C96 42 91 60 99 60C106 60 110 42 112 28L108 60C110 42 118 27 126 28C134 29 129 44 128 51C127 57 129 60 133 60C142 60 147 32 151 6C147 30 142 48 143 54C143 58 146 60 150 60C158 60 164 44 168 27C167 39 177 45 176 53C174 62 163 62 160 57C168 62 181 58 187 44C193 30 201 12 197 5C193 0 189 8 188 20L184 60C187 42 195 28 203 28C211 28 207 44 206 51C205 57 207 60 211 60C217 60 217 52 218 45C219 35 225 28 233 28C243 28 248 35 248 44C248 53 242 60 233 60C224 60 218 53 218 45C219 34 228 28 238 30C250 33 258 33 266 28L259 88C262 66 266 28 283 28C293 28 298 35 297 45C296 54 289 61 280 61C272 61 268 57 266 52C272 66 296 68 314 60C332 52 346 50 372 60";

  /** Up to six colors that show on a dark desk. */
  const colors = $derived.by(() => {
    const loaded = (shop.data?.printer.units ?? [])
      .flatMap(u => u.slots)
      .flatMap(slot => (slot.loaded ? slot.hex.slice(0, 2) : []));
    const visible = [...new Set(loaded.map(hex => hex.slice(0, 7)))].filter(hex => isHex(hex) && brightness(hex) > 52);
    const vivid = visible.filter(hex => saturation(hex) > 50).slice(0, 6);
    if (vivid.length) return vivid;
    return visible.length ? [visible[0]] : DEFAULT;
  });
  const stops = $derived(colors.length > 1 ? colors : [colors[0], colors[0]]);

  let svg = $state<SVGElement>();
</script>

{#snippet gradientStops()}{#each stops as color, i}<stop
      offset={i / (stops.length - 1)}
      stop-color={color}
    />{/each}{/snippet}
{#snippet line(d: string, className: string)}
  <g class="ln {className}">
    {#each ["e", "m", "h"] as layer (layer)}<path class={layer} pathLength="1" {d} />{/each}
  </g>
{/snippet}

<!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events -->
<h1 aria-label="printshop" id="mark" style:--glow={colors[colors.length >> 1]} onclick={() => svg && replay(svg, "go")}>
  {#if shop.data || shop.unreachable}
    <svg class="wm go" viewBox="0 -3 378 96" aria-hidden="true" bind:this={svg}>
      <defs>
        <!-- wordmark.css paints the strand with this one -->
        <linearGradient id="wmg" gradientUnits="userSpaceOnUse" x1="0" x2="376" y1="0" y2="0">
          {@render gradientStops()}
        </linearGradient>
        <linearGradient id="wms" gradientUnits="userSpaceOnUse" x1="8" x2="55" y1="28" y2="54">
          {@render gradientStops()}
        </linearGradient>
      </defs>
      {@render line(STEM, "stem")}
      <circle cx="31" cy="42" r="25.2" fill="#0009" /><circle class="turns" cx="31" cy="42" r="24" fill="url(#wms)" />
      <g stroke="#000" stroke-opacity=".22" stroke-width="1.2">
        {#each [21.2, 18.4, 15.6, 12.8] as r}<circle cx="31" cy="42" {r} />{/each}
      </g>
      <path d="M13 32A20.6 20.6 0 0 1 29.5 21.4" stroke="#fff" stroke-opacity=".6" stroke-width="2.2" /><circle
        cx="31"
        cy="42"
        r="10"
        fill="#17191d"
        stroke="#e9edf2"
        stroke-width="2.2"
      />
      {@render line(STRAND, "word")}{@render line(TEE, "tee")}
      <circle class="dot" cx="101.5" cy="12.5" r="4.2" fill={stops[1]} stroke="#0008" stroke-width="1.5" />
    </svg>
  {/if}
</h1>
