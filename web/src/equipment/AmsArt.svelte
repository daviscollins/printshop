<script lang="ts">
  // An AMS with four spools, or an AMS HT with one
  import type { AmsUnit } from "../types";
  import SlotRoll from "./SlotRoll.svelte";

  let { unit, ht = false }: { unit: AmsUnit | null; ht?: boolean } = $props();
  const id = $props.id();
</script>

{#if ht}
  <svg viewBox="0 0 110 168" aria-hidden="true">
    <defs>
      <linearGradient {id} x2="0" y2="1">
        <stop stop-color="#4b535d" /><stop offset="1" stop-color="#23282e" />
      </linearGradient>
    </defs>
    <path d="M8 104V56Q8 8 55 8t47 48v48z" fill="#10151ab0" />
    <SlotRoll slot={unit?.slots[0]} x={32} y={34} w={46} h={60} />
    <path d="M8 104V56Q8 8 55 8t47 48v48z" fill="none" stroke="#fff" stroke-opacity=".3" stroke-width="1.500" />
    <path d="M23 26q-8 10-8 28" fill="none" stroke="#fff" stroke-opacity=".5" stroke-width="3" stroke-linecap="round" />
    <rect x="3" y="102" width="104" height="64" rx="10" fill="url(#{id})" />
    <rect x="24" y="120" width="62" height="24" rx="5" fill="#0b0f13" />
    <text x="55" y="137" text-anchor="middle" font-size="14" font-weight="600" fill="#a9e2ea" font-family="var(--din)">
      {unit?.humidity != null ? Math.round(unit.humidity) + "%" : ""}
    </text>
  </svg>
{:else}
  <svg viewBox="0 0 250 128" aria-hidden="true">
    <defs>
      <linearGradient {id} x2="0" y2="1">
        <stop stop-color="#4b535d" /><stop offset="1" stop-color="#23282e" />
      </linearGradient>
    </defs>
    <path d="M12 82V46Q12 8 50 8h150q38 0 38 38v36z" fill="#8493a433" />
    <path d="M12 82V46Q12 8 50 8h150q38 0 38 38v36z" fill="#1015199c" />
    {#each [0, 1, 2, 3] as i}<SlotRoll slot={unit?.slots[i]} x={38 + i * 45} y={28} w={39} h={49} />{/each}
    <path
      d="M12 82V46Q12 8 50 8h150q38 0 38 38v36z"
      fill="none"
      stroke="#fff"
      stroke-opacity=".3"
      stroke-width="1.500"
    />
    <path d="M28 19q-9 9-9 28" fill="none" stroke="#fff" stroke-opacity=".5" stroke-width="3" stroke-linecap="round" />
    <rect x="5" y="80" width="240" height="46" rx="9" fill="url(#{id})" />
    <rect x="5" y="80" width="240" height="1.500" fill="#fff" opacity=".3" />
    <rect x="116" y="76" width="18" height="6" rx="2" fill="#c3cad2" />
    {#each [0, 1, 2, 3] as i}<rect
        x={41 + i * 50}
        y="98"
        width="18"
        height="5"
        rx="2.500"
        fill={unit?.slots[i]?.loaded ? "#e9f4ff" : "#0009"}
      />{/each}
  </svg>
{/if}
