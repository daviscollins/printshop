<script lang="ts">
  // An AMS lite from the front: a center arm on a foot, two spools to a side with the back pair higher, and the
  // feeders above them. Slots 1 and 2 are on the left, 3 and 4 on the right; 2 and 3 are the lower, front pair.
  import { downward, paint } from "../filament/paint";
  import { isHex } from "../lib/color";
  import type { Look } from "../types";

  interface Props {
    /** What's on each of the four slots, or null for a bare hub. */
    spools: (null | (Partial<Look> & { full: number }))[];
    /** Plainer, to sit with the other drawings on the Equipment tab: no glints, holes or slot numbers. */
    flat?: boolean;
  }
  let { spools, flat = false }: Props = $props();
  const id = $props.id();

  // Where each slot's spool sits, by slot number
  const PLACES = [
    { x: 126, y: 100, r: 60 },
    { x: 98, y: 208, r: 72 },
    { x: 282, y: 208, r: 72 },
    { x: 254, y: 100, r: 60 },
  ];
  const BACK = [0, 3];
  const FRONT = [1, 2];

  /** A slice of a ring, for light catching the windings and for the hub's grips. */
  function wedge(x: number, y: number, inner: number, outer: number, from: number, to: number) {
    const at = (r: number, a: number) =>
      `${(x + r * Math.cos((a * Math.PI) / 180)).toFixed(1)} ${(y + r * Math.sin((a * Math.PI) / 180)).toFixed(1)}`;
    return `M${at(inner, from)}L${at(outer, from)}A${outer} ${outer} 0 0 1 ${at(outer, to)}L${at(inner, to)}A${inner} ${inner} 0 0 0 ${at(inner, from)}Z`;
  }

  /** The holes round a clear flange. */
  const holes = Array.from({ length: 36 }, (_, i) => (i * Math.PI) / 18);
</script>

{#snippet spool(n: number)}
  {const place = $derived(PLACES[n])}
  {const x = $derived(place.x)}
  {const y = $derived(place.y)}
  {const r = $derived(place.r)}
  {const look = $derived(spools[n])}
  {const p = $derived(look ? paint(look, look.full) : null)}
  {const core = $derived(r * 0.34)}
  {const wound = $derived(p ? (r * p.radius) / 50 : core)}
  {const colors = $derived((look?.hex ?? []).filter(isHex))}
  {#if !flat}<circle class="cast" cx={x} cy={y} {r} fill="#000" opacity=".6" filter="url(#{id}soft)" />{/if}
  <!-- the far flange, seen as the spool's thickness -->
  <circle cx={x < 190 ? x - 5 : x + 5} cy={y - 3} {r} fill="#3a3d42" stroke="#8b9097" stroke-width="1.5" />
  <circle cx={x} cy={y} {r} fill="#4a4e55" />
  {#if p}
    {#if colors.length > 1}
      <linearGradient id="{id}c{n}" x2="0" y2="1">
        {#each downward(colors) as { at, color }, i (i)}<stop offset={at} stop-color={color} />{/each}
      </linearGradient>
    {/if}
    <g opacity={look?.clear && !flat ? 0.62 : 1}>
      <circle
        cx={x}
        cy={y}
        r={wound}
        fill={p.split
          ? colors[0]
          : colors.length > 1
            ? `url(#${id}c${n})`
            : /^linear-gradient\(([^,]+)/.exec(p.css)?.[1]}
      />
      {#if p.split}
        <!-- a color shift: the light brings out the other colors, where the shine below is -->
        {const others = $derived(colors.slice(1))}
        {const wide = $derived(76 / others.length)}
        <g class={{ sheen: !flat }} style:transform-origin="{x}px {y}px">
          {#each flat ? [-60, 120] : [-90, 90] as a (a)}{#each others as color, i (i)}{const from = $derived(
                a - 38 + i * wide,
              )}<path
                d={wedge(x, y, core, wound - 1, from, from + wide)}
                fill={color}
                filter="url(#{id}blur)"
              />{/each}{/each}
        </g>
      {/if}
      {#each { length: Math.max(0, Math.floor((wound - core - 3) / 2.6)) }, i (i)}<circle
          cx={x}
          cy={y}
          r={core + 2 + i * 2.6}
          fill="none"
          stroke={p.dark ? "#fff" : "#000"}
          stroke-opacity=".13"
        />{/each}
      {#if !flat}
        <circle cx={x} cy={y} r={wound} fill="url(#{id}shade)" />
        <g class="sheen" style:transform-origin="{x}px {y}px">
          {#each [0, 180] as a (a)}<path
              d={wedge(x, y, core, wound, a - 24, a + 24)}
              opacity={0.16 + p.glare * 0.2}
              filter="url(#{id}blur)"
            />{/each}
          {#each [-90, 90] as a (a)}
            <path
              d={wedge(x, y, core, wound, a - 20, a + 20)}
              fill="#fff3da"
              opacity={0.1 + p.glare * 0.45}
              filter="url(#{id}blur)"
            />
            <path
              d={wedge(x, y, core, wound - 1, a - 5, a + 5)}
              fill="#fff"
              opacity={0.08 + p.glare * 0.6}
              filter="url(#{id}fine)"
            />
          {/each}
        </g>
      {:else}
        <!-- the light AmsArt.svelte puts on its spools, and a softer streak of it across the windings -->
        <circle cx={x} cy={y} r={wound} fill="url(#{id}round)" />
        {#each [-60, 120] as a (a)}<path
            d={wedge(x, y, core, wound, a - 16, a + 16)}
            fill="#fff"
            opacity=".2"
            filter="url(#{id}blur)"
          />{/each}
      {/if}
    </g>
  {/if}
  <!-- the clear outer flange: a ring of holes, its rim, and light from above -->
  {#if !flat}
    {#each holes as a (a)}<circle
        cx={x + r * 0.91 * Math.cos(a)}
        cy={y + r * 0.91 * Math.sin(a)}
        r="1.6"
        fill="#0c0d0f"
        stroke="#fff"
        stroke-opacity=".3"
        stroke-width=".6"
      />{/each}
    <circle cx={x} cy={y} r={r - 2} fill="url(#{id}above)" />
  {/if}
  <circle cx={x} cy={y} r={r - 1.5} fill="none" stroke="url(#{id}{flat ? 'edge' : 'rim'})" stroke-width="3.5" />
  {#if !flat}<circle class="near" cx={x} cy={y} r={core} fill="#000" opacity=".6" filter="url(#{id}blur)" />{/if}
  <circle cx={x} cy={y} r={core} fill="url(#{id}{flat ? 'edge' : 'hub'})" />
  {#each [90, 210, 330] as a (a)}<path
      d={wedge(x, y, core * 0.5, core * 0.96, a - 11, a + 11)}
      fill="#6c7077"
      opacity=".75"
    />{/each}
  <circle cx={x} cy={y} r={core * 0.55} fill="#2a2d31" stroke="#e8eaed" stroke-width="1.5" />
  {#if !flat}<text {x} y={y + 6}>{n + 1}</text>{/if}
{/snippet}

<svg viewBox="0 0 380 326" aria-hidden="true">
  <defs>
    <linearGradient id="{id}arm">
      <stop stop-color="#8d9196" /><stop offset=".3" stop-color="#f4f5f6" /><stop offset=".62" stop-color="#d3d6da" />
      <stop offset="1" stop-color="#787c82" />
    </linearGradient>
    <linearGradient id="{id}base" x2="0" y2="1">
      <stop stop-color="#6a6e74" /><stop offset=".45" stop-color="#46494e" /><stop offset="1" stop-color="#232528" />
    </linearGradient>
    <linearGradient id="{id}foot" x2="0" y2="1">
      <stop stop-color="#73777d" /><stop offset="1" stop-color="#4a4e54" />
    </linearGradient>
    <linearGradient id="{id}pod">
      <stop stop-color="#1d1f22" /><stop offset=".32" stop-color="#6b6f76" /><stop offset="1" stop-color="#26282c" />
    </linearGradient>
    <linearGradient id="{id}brass">
      <stop stop-color="#9a7400" /><stop offset=".35" stop-color="#ffe27a" /><stop offset="1" stop-color="#b98c00" />
    </linearGradient>
    <linearGradient id="{id}rim" x2="0" y2="1">
      <stop stop-color="#fffaf0" /><stop offset=".4" stop-color="#aeb4bb" stop-opacity=".7" />
      <stop offset=".7" stop-color="#5b6067" stop-opacity=".8" /><stop
        offset="1"
        stop-color="#7d838a"
        stop-opacity=".9"
      />
    </linearGradient>
    <radialGradient id="{id}shade">
      <stop offset=".35" stop-color="#000" stop-opacity=".35" /><stop offset=".55" stop-color="#000" stop-opacity="0" />
      <stop offset=".82" stop-color="#000" stop-opacity="0" /><stop offset="1" stop-color="#000" stop-opacity=".4" />
    </radialGradient>
    <radialGradient id="{id}hub" cx=".36" cy=".3" r=".8">
      <stop stop-color="#fafbfc" /><stop offset=".55" stop-color="#b4b8be" /><stop offset="1" stop-color="#5d6167" />
    </radialGradient>
    <linearGradient id="{id}round" x2="0" y2="1">
      <stop stop-color="#000" stop-opacity=".1" /><stop offset=".22" stop-color="#fff" stop-opacity=".24" />
      <stop offset=".55" stop-color="#000" stop-opacity=".04" /><stop offset="1" stop-color="#000" stop-opacity=".38" />
    </linearGradient>
    <linearGradient id="{id}edge" x2="0" y2="1">
      <stop stop-color="#bcc4cd" /><stop offset="1" stop-color="#6f7984" />
    </linearGradient>
    <linearGradient id="{id}above" x2="0" y2="1">
      <stop stop-color="#fff3da" stop-opacity=".26" /><stop offset=".4" stop-color="#fff3da" stop-opacity="0" />
      <stop offset=".6" stop-color="#000" stop-opacity="0" /><stop offset="1" stop-color="#000" stop-opacity=".42" />
    </linearGradient>
    <!-- the lamp is above, so upright things are brightest at the top -->
    <linearGradient id="{id}fall" x2="0" y2="1">
      <stop stop-color="#fff3da" stop-opacity=".35" /><stop offset=".25" stop-color="#fff3da" stop-opacity="0" />
      <stop offset=".45" stop-color="#000" stop-opacity="0" /><stop offset="1" stop-color="#000" stop-opacity=".5" />
    </linearGradient>
    <filter id="{id}fine" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="1.4" /></filter>
    <filter id="{id}soft" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="6" /></filter>
    <filter id="{id}blur"><feGaussianBlur stdDeviation="3" /></filter>
  </defs>

  {#if !flat}<ellipse cx="190" cy="318" rx="136" ry="8" fill="#000" opacity=".6" filter="url(#{id}soft)" />{/if}
  <path d="M120 290C158 280 172 262 174 232H206C208 262 222 280 260 290Z" fill="url(#{id}base)" />
  <!-- the foot, with a flat front -->
  <rect x="74" y="286" width="232" height="34" rx="11" fill="url(#{id}foot)" />
  <path d="M84 287.5H296" stroke="#fff" stroke-opacity=".35" stroke-width="1.5" stroke-linecap="round" />
  {#each BACK as n (n)}{@render spool(n)}{/each}
  {#if !flat}<rect
      class="near"
      x="172"
      y="30"
      width="36"
      height="246"
      rx="18"
      opacity=".55"
      filter="url(#{id}blur)"
    />{/if}
  <!-- flat, it stands against the pale wall, so it's darker than it is and has an edge -->
  <rect
    x="172"
    y="30"
    width="36"
    height="246"
    rx="18"
    fill={flat ? "#868d96" : `url(#${id}arm)`}
    stroke={flat ? "#565d66" : "none"}
    stroke-width="4"
  />
  {#if !flat}<rect x="172" y="30" width="36" height="246" rx="18" fill="url(#{id}fall)" />{/if}
  <!-- the motor blocks, their feeders and couplers -->
  {#each [124, 208] as left (left)}
    {#if !flat}<path class="near" d="M{left} 40h48v40h-11v26h-26v-26h-11z" opacity=".6" filter="url(#{id}blur)" />{/if}
    <rect x={left} y="30" width="48" height="50" rx="11" fill={flat ? "#474c53" : `url(#${id}pod)`} />
    {#each [13, 35] as dx (dx)}<ellipse cx={left + dx} cy="31" rx="11" ry="5" fill="#565a61" stroke="#888d94" />{/each}
    <rect x={left + 11} y="76" width="26" height="30" rx="7" fill={flat ? "#3b4046" : `url(#${id}pod)`} />
    <rect x={left + 19} y="66" width="10" height="14" rx="3" fill={flat ? "#e0b32c" : `url(#${id}brass)`} />
    <circle cx={left + 24} cy="65" r="4" fill="#111" />
  {/each}
  {#each FRONT as n (n)}{@render spool(n)}{/each}
</svg>

<style>
  svg {
    display: block;
    width: 100%;
    height: auto;
    overflow: visible;
  }
  /* shadows within it fall the way the whole stand's does, and the shine turns with the lamp */
  .cast {
    translate: calc(var(--sx) * 0.6) calc(var(--sy) * 0.6);
  }
  .near {
    translate: calc(var(--sx) * 0.3) calc(var(--sy) * 0.3);
  }
  .sheen {
    rotate: var(--sheen);
  }
  text {
    fill: #f2eee6;
    font: 700 18px system-ui;
    text-anchor: middle;
  }
</style>
