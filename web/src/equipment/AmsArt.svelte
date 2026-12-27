<script lang="ts">
  // An AMS with four spools, or an AMS HT with one, from the front. The ones on the desk at the top of the page are
  // drawn by printer/Ams.svelte.
  import type { AmsUnit, Slot } from "../types";

  let { unit, ht = false, name = "" }: { unit: AmsUnit | null; ht?: boolean; name?: string } = $props();
  const id = $props.id();
  /** The first AMS has a clearer lid, dark corner posts and duller gears than the AMS 2 Pro. */
  const older = $derived(!/2\s?Pro/i.test(unit?.model || name));
  const readings = $derived(
    [
      unit?.humidity != null && Math.round(unit.humidity) + "%",
      unit?.temp != null && Math.round(unit.temp) + "°",
    ].filter(Boolean),
  );
</script>

<!-- A spool standing in the lid: two flanges, and the filament wound between them -->
{#snippet spool(slot: Slot | undefined, x: number, width: number, top: number, bottom: number, key: string)}
  {const colors = $derived(slot?.loaded ? slot.hex : [])}
  {#if colors.length}
    <linearGradient id="{id}-{key}" x2="0" y2="1">
      {#each colors as color, i}<stop
          offset={colors.length > 1 ? i / (colors.length - 1) : 0}
          stop-color={color}
        />{/each}
    </linearGradient>
    <rect x={x + 8} y={top + 5} width={width - 16} height={bottom - top - 5} rx="7" fill="url(#{id}-{key})" />
    <!-- the windings run up and over, so from the front they're upright lines -->
    {#each [0, 1, 2, 3, 4, 5] as line}<path
        d="M{x + 11 + line * ((width - 22) / 5)} {top + 9}V{bottom}"
        stroke="#000"
        stroke-opacity=".16"
      />{/each}
    <rect x={x + 8} y={top + 13} width={width - 16} height="11" fill="#fff" opacity=".3" />
  {:else}
    <rect x={x + 8} y={(top + bottom) / 2} width={width - 16} height="14" rx="4" fill="#0008" />
  {/if}
  {#each [x, x + width - 8] as edge}
    <rect x={edge} y={top} width="8" height={bottom - top} rx="4" fill="#aeb6bf" opacity={older ? 0.45 : 0.62} />
  {/each}
{/snippet}

{#if ht}
  <svg viewBox="0 0 100 190" aria-hidden="true">
    <defs>
      <linearGradient {id} x2="0" y2="1">
        <stop stop-color="#2b2e33" /><stop offset="1" stop-color="#121418" />
      </linearGradient>
    </defs>
    <path d="M8 96V42Q8 8 42 8h16q34 0 34 34v54z" fill="#2a3038" opacity=".55" />
    {@render spool(unit?.slots[0], 16, 68, 18, 94, "s")}
    <path
      d="M8 96V42Q8 8 42 8h16q34 0 34 34v54z"
      fill="#10151a"
      fill-opacity=".14"
      stroke="#fff"
      stroke-opacity=".45"
    />
    <path
      d="M17 28q-4 9-4 22v34"
      fill="none"
      stroke="#fff"
      stroke-opacity=".5"
      stroke-width="3"
      stroke-linecap="round"
    />
    <!-- the drying box, its screen and the catch on the lid -->
    <rect x="3" y="94" width="94" height="90" rx="6" fill="url(#{id})" />
    <path d="M5 98h7v82H5zM88 98h7v82h-7z" fill="#fff" opacity=".09" />
    <rect x="3" y="94" width="94" height="1.5" fill="#fff" opacity=".35" />
    <rect x="36" y="90" width="28" height="7" rx="2" fill="#9aa1a8" />
    <rect x="13" y="103" width="74" height="27" rx="3" fill="#050608" />
    <g font-family="var(--din)" font-size="13" font-weight="600" fill="#e9f4ff" text-anchor="middle">
      {#each readings as reading, i}<text x={readings.length > 1 ? 32 + i * 36 : 50} y="121">{reading}</text>{/each}
    </g>
    <rect x="12" y="184" width="76" height="5" rx="2" fill="#0b0c0e" />
  </svg>
{:else}
  <svg viewBox="0 0 250 154" aria-hidden="true">
    <defs>
      <linearGradient {id} x2="0" y2="1">
        <stop stop-color="#343840" /><stop offset="1" stop-color="#17191d" />
      </linearGradient>
    </defs>
    <!-- the smoked lid and the spools in it -->
    <path d="M9 92V48Q9 7 56 7h138q47 0 47 41v44z" fill="#2a3038" opacity={older ? 0.34 : 0.55} />
    {#each [0, 1, 2, 3] as i}
      {@render spool(unit?.slots[i], 18 + i * 54, 52, 15, 92, `${i}`)}
    {/each}
    <path
      d="M9 92V48Q9 7 56 7h138q47 0 47 41v44z"
      fill="#10151a"
      fill-opacity={older ? 0.04 : 0.12}
      stroke="#fff"
      stroke-opacity=".5"
    />
    <path
      d="M22 30q-6 9-6 22v30"
      fill="none"
      stroke="#fff"
      stroke-opacity=".55"
      stroke-width="3"
      stroke-linecap="round"
    />
    <path d="M44 14h162" stroke="#fff" stroke-opacity={older ? 0.55 : 0.3} stroke-width="3" stroke-linecap="round" />
    <!-- the base, with a clear front onto the four feeders -->
    <rect x="5" y="88" width="240" height="61" rx="6" fill="url(#{id})" />
    {#each [0, 1, 2, 3] as i}
      {const x = $derived(44 + i * 54)}
      <path d="M{x - 11} 115h22l2 27h-26z" fill={older ? "#666b71" : "#82878e"} />
      <rect x={x - 14} y="99" width="28" height="18" rx="3" fill="#0c0e11" stroke="#fff" stroke-opacity=".2" />
      <circle cx={x - 5} cy="108" r="5" fill={older ? "#7d7232" : "#b97a26"} />
      <circle cx={x + 6} cy="109" r="3.5" fill={older ? "#5f5828" : "#8d5d1f"} />
      <rect x={x - 8} y="143" width="16" height="3" rx="1.5" fill={unit?.slots[i]?.loaded ? "#e9f4ff" : "#0009"} />
    {/each}
    <path d="M5 94q0-6 6-6h9v61h-9q-6 0-6-6zM245 94q0-6-6-6h-9v61h9q6 0 6-6z" fill={older ? "#2f3338" : "#8b9096"} />
    <rect x="5" y="88" width="240" height="2" fill="#fff" opacity=".32" />
    <rect x={older ? 103 : 116} y="83" width="18" height="7" rx="2" fill="#cfd4d9" />
    <rect x="18" y="149" width="214" height="4" rx="2" fill="#0b0c0e" />
  </svg>
{/if}
