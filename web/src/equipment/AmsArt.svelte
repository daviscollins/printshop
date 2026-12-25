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
    <SlotRoll slot={unit?.slots[0]} x={30} y={30} w={50} h={62} />
    <path d="M8 104V56Q8 8 55 8t47 48v48z" fill="none" stroke="#fff" stroke-opacity=".3" stroke-width="1.500" />
    <path d="M24 26q-8 12-8 30" fill="none" stroke="#fff" stroke-opacity=".5" stroke-width="3" stroke-linecap="round" />
    <rect x="3" y="102" width="104" height="64" rx="10" fill="url(#{id})" />
    <rect x="24" y="120" width="62" height="24" rx="5" fill="#0b0f13" />
    <text x="55" y="137" text-anchor="middle" font-size="14" font-weight="600" fill="#a9e2ea" font-family="var(--din)">
      {unit?.humidity != null ? Math.round(unit.humidity) + "%" : ""}
    </text>
  </svg>
{:else}
  <svg viewBox="0 0 250 112" aria-hidden="true">
    <defs>
      <linearGradient {id} x2="0" y2="1">
        <stop stop-color="#4b535d" /><stop offset="1" stop-color="#23282e" />
      </linearGradient>
    </defs>
    <path d="M12 66V42Q12 8 50 8h150q38 0 38 34v24z" fill="#8493a433" />
    <path d="M12 66V42Q12 8 50 8h150q38 0 38 34v24z" fill="#1015199c" />
    {#each [0, 1, 2, 3] as i}<SlotRoll slot={unit?.slots[i]} x={29 + i * 50} y={21} w={42} h={42} />{/each}
    <path
      d="M12 66V42Q12 8 50 8h150q38 0 38 34v24z"
      fill="none"
      stroke="#fff"
      stroke-opacity=".3"
      stroke-width="1.500"
    />
    <path
      d="M30 16q-10 8-10 26"
      fill="none"
      stroke="#fff"
      stroke-opacity=".5"
      stroke-width="3"
      stroke-linecap="round"
    />
    <rect x="5" y="64" width="240" height="46" rx="9" fill="url(#{id})" />
    <rect x="5" y="64" width="240" height="1.500" fill="#fff" opacity=".3" />
    {#each [0, 1, 2, 3] as i}<rect
        x={41 + i * 50}
        y="82"
        width="18"
        height="5"
        rx="2.500"
        fill={unit?.slots[i]?.loaded ? "#e9f4ff" : "#0009"}
      />{/each}
  </svg>
{/if}
