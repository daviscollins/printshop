<script lang="ts">
  // An AMS with four spools, an AMS HT with one, or an AMS lite's open stand, from the front. The lid curves from front to back, so from here
  // it's nearly square, and the curve only shows in how the light falls on it.
  import LiteStand from "../printer/LiteStand.svelte";
  import type { AmsUnit, Slot } from "../types";

  let { unit, ht = false, lite = false }: { unit: AmsUnit | null; ht?: boolean; lite?: boolean } = $props();
  const onStand = $derived(
    [1, 2, 3, 4].map(n => {
      const slot = unit?.slots.find(s => s.n === n);
      return slot?.loaded ? { hex: slot.hex, line: slot.line, clear: slot.clear, full: 1 } : null;
    }),
  );
  const id = $props.id();
</script>

<!-- A spool seen edge-on: the filament between two flanges, going down into the base -->
{#snippet spool(slot: Slot | undefined, n: number, x: number, top: number, width: number, bottom: number)}
  {#if slot?.loaded}
    <linearGradient id="{id}f{n}" x2="0" y2="1">
      {#each slot.hex as color, i}<stop
          offset={slot.hex.length > 1 ? i / (slot.hex.length - 1) : 0}
          stop-color={color}
        />{/each}
    </linearGradient>
    <rect x={x + 2} y={top + 5} width={width - 4} height={bottom - top - 5} fill="url(#{id}f{n})" />
    <rect x={x + 2} y={top + 5} width={width - 4} height={bottom - top - 5} fill="url(#{id}r)" />
    {#each [x, x + width - 4] as edge}<rect
        x={edge}
        y={top}
        width="4"
        height={bottom - top}
        rx="1.5"
        fill="url(#{id}e)"
      />{/each}
  {/if}
{/snippet}

{#if lite}
  <LiteStand spools={onStand} flat />
{:else}
  <svg viewBox={ht ? "0 0 100 176" : "0 0 250 138"} aria-hidden="true">
    <defs>
      <linearGradient id="{id}b" x2="0" y2="1">
        <stop stop-color="#4c535c" /><stop offset="1" stop-color="#282d33" />
      </linearGradient>
      <!-- inside the lid -->
      <linearGradient id="{id}l" x2="0" y2="1">
        <stop stop-color="#6d7680" /><stop offset="1" stop-color="#343a42" />
      </linearGradient>
      <!-- light on something round -->
      <linearGradient id="{id}r" x2="0" y2="1">
        <stop stop-color="#000" stop-opacity=".1" /><stop offset=".22" stop-color="#fff" stop-opacity=".24" /><stop
          offset=".55"
          stop-color="#000"
          stop-opacity=".04"
        /><stop offset="1" stop-color="#000" stop-opacity=".38" />
      </linearGradient>
      <linearGradient id="{id}e" x2="0" y2="1">
        <stop stop-color="#bcc4cd" /><stop offset="1" stop-color="#6f7984" />
      </linearGradient>
      <!-- the lid's own shine, strongest where it curves away at the top -->
      <linearGradient id="{id}g" x2="0" y2="1">
        <stop stop-color="#fff" stop-opacity=".4" /><stop offset=".28" stop-color="#fff" stop-opacity=".05" /><stop
          offset="1"
          stop-color="#fff"
          stop-opacity="0"
        />
      </linearGradient>
    </defs>

    {#if ht}
      <path d="M8 104V18Q8 5 21 5h58q13 0 13 13v86z" fill="url(#{id}l)" />
      {@render spool(unit?.slots[0], 0, 20, 17, 60, 106)}
      <path
        d="M8 104V18Q8 5 21 5h58q13 0 13 13v86z"
        fill="url(#{id}g)"
        stroke="#e8edf2"
        stroke-opacity=".45"
        stroke-width="1.5"
      />
      <rect x="3" y="98" width="94" height="74" rx="8" fill="url(#{id}b)" />
      <path d="M11 98.75h78" stroke="#fff" stroke-opacity=".3" stroke-width="1.5" stroke-linecap="round" />
      <rect x="16" y="112" width="68" height="28" rx="5" fill="#0d1014" />
      <text
        x="50"
        y="132"
        text-anchor="middle"
        font-size="17"
        font-weight="600"
        fill="#a9e2ea"
        font-family="var(--din)"
      >
        {unit?.humidity != null ? Math.round(unit.humidity) + "%" : ""}
      </text>
      <rect x="39" y="95" width="22" height="6" rx="2" fill="#aab3bd" />
    {:else}
      <path d="M12 86V19Q12 5 26 5h198q14 0 14 14v67z" fill="url(#{id}l)" />
      {#each [0, 1, 2, 3] as i}{@render spool(unit?.slots[i], i, 24 + i * 53, 17, 43, 88)}{/each}
      <path
        d="M12 86V19Q12 5 26 5h198q14 0 14 14v67z"
        fill="url(#{id}g)"
        stroke="#e8edf2"
        stroke-opacity=".45"
        stroke-width="1.5"
      />
      <rect x="4" y="80" width="242" height="54" rx="8" fill="url(#{id}b)" />
      <path d="M12 80.75h226" stroke="#fff" stroke-opacity=".3" stroke-width="1.5" stroke-linecap="round" />
      <!-- the smoked front, with a feeder under each spool and a light that says it's loaded -->
      <rect x="16" y="91" width="218" height="34" rx="5" fill="#14181d" />
      {#each [0, 1, 2, 3] as i}
        <path d="M{31.5 + i * 53} 125v-17q0-6 6-6h16q6 0 6 6v17z" fill="#2b3139" />
        <rect
          x={38.5 + i * 53}
          y="110"
          width="14"
          height="4"
          rx="2"
          fill={unit?.slots[i]?.loaded ? "#e9f4ff" : "#ffffff26"}
        />
      {/each}
      <rect x="113" y="77" width="24" height="6" rx="2" fill="#aab3bd" />
    {/if}
  </svg>
{/if}
