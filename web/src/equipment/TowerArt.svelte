<script lang="ts">
  // An H3C or P3C from the front: one tower, its own AMS on top and a row of docks behind the door
  import type { AmsUnit } from "../types";

  interface Props {
    /** The P3C: narrower for its height, a darker gray, and a taller AMS. */
    slim: boolean;
    on: boolean;
    printing: boolean;
    unit?: AmsUnit | null;
    /** Which docks have a tool, by position. */
    docks: boolean[];
    /** The one whose tool is on the head, so not hanging in it. */
    out?: number;
  }
  let { slim, on, printing, unit = null, docks, out }: Props = $props();

  const id = $props.id();
  const height = $derived(slim ? 636 : 571);
  /** Where the AMS ends and the printer begins. */
  const seam = $derived(slim ? 280 : 234);
  /** Where its lid ends and the smoked panel begins. */
  const lid = $derived(seam - 92);
  const gray = $derived(slim ? ["#8b8f94", "#74787d", "#5d6166"] : ["#d3d6da", "#bcc0c5", "#a0a4a9"]);

  // Odd slots stand in front and the even ones behind, between them
  const spools = $derived.by(() => {
    const width = 200 / Math.ceil(docks.length / 2);
    return docks.map((_, i) => ({
      slot: unit?.slots.find(s => s.n === i + 1),
      back: i % 2 === 1,
      x: 40 + (i * width) / 2 + 3,
      width: width - 6,
    }));
  });
  /** How tall the spools in front are, and those behind. */
  const front = $derived(slim ? 90 : 68);
  const behind = $derived(slim ? 58 : 44);
  const pitch = $derived(212 / docks.length);
  const door = $derived({ top: seam + 26, bottom: height - 26 });
  const bed = $derived(door.top + (door.bottom - door.top) * 0.68);
</script>

{#snippet spool({ slot, back, x, width }: (typeof spools)[number], i: number)}
  {#if slot?.loaded}
    {const y = $derived(lid - 2 - front - (back ? behind + 2 : 0))}
    {const tall = $derived(back ? behind : front)}
    <linearGradient id="{id}f{i}" x2="0" y2="1">
      {#each slot.hex as color, at}<stop
          offset={slot.hex.length > 1 ? at / (slot.hex.length - 1) : 0}
          stop-color={color}
        />{/each}
    </linearGradient>
    <rect x={x + 2} y={y + 4} width={width - 4} height={tall - 4} fill="url(#{id}f{i})" />
    <rect x={x + 2} y={y + 4} width={width - 4} height={tall - 4} fill="url(#{id}r)" />
    {#each [x, x + width - 3.5] as edge}<rect x={edge} {y} width="3.5" height={tall} rx="1.5" fill="#9aa3ad" />{/each}
    {#if back}<rect {x} {y} {width} height={tall} fill="#1b2026" opacity=".3" />{/if}
  {/if}
{/snippet}

<svg viewBox="0 0 280 {height}" aria-hidden="true">
  <defs>
    <linearGradient id="{id}b" x2="0" y2="1">
      {#each gray as color, i}<stop offset={i / 2} stop-color={color} />{/each}
    </linearGradient>
    <linearGradient id="{id}l" x2="0" y2="1">
      <stop stop-color="#6d7680" /><stop offset="1" stop-color="#343a42" />
    </linearGradient>
    <linearGradient id="{id}r" x2="0" y2="1">
      <stop stop-color="#000" stop-opacity=".1" /><stop offset=".22" stop-color="#fff" stop-opacity=".24" />
      <stop offset=".55" stop-color="#000" stop-opacity=".04" /><stop offset="1" stop-color="#000" stop-opacity=".38" />
    </linearGradient>
    <linearGradient id="{id}g" x2="0" y2="1">
      <stop stop-color="#fff" stop-opacity=".4" /><stop offset=".28" stop-color="#fff" stop-opacity=".05" />
      <stop offset="1" stop-color="#fff" stop-opacity="0" />
    </linearGradient>
    <linearGradient id="{id}c" x2="0" y2="1">
      <stop stop-color={on ? "#c9d3dd" : "#17191c"} /><stop offset="1" stop-color={on ? "#7e8b98" : "#0c0d0f"} />
    </linearGradient>
  </defs>

  <!-- the AMS: its clear lid, and the smoked panel its tubes come down behind -->
  <path d="M10 {seam}V34Q10 6 38 6h204q28 0 28 28V{seam}z" fill="url(#{id}b)" />
  <path d="M20 {lid}V38Q20 16 42 16h196q22 0 22 22V{lid}z" fill="url(#{id}l)" />
  {#each spools as one, i}{#if one.back}{@render spool(one, i)}{/if}{/each}
  {#each spools as one, i}{#if !one.back}{@render spool(one, i)}{/if}{/each}
  <path
    d="M20 {lid}V38Q20 16 42 16h196q22 0 22 22V{lid}z"
    fill="url(#{id}g)"
    stroke="#e8edf2"
    stroke-opacity=".45"
    stroke-width="1.5"
  />
  <path d="M20 {lid}h240v84H20z" fill="#14181d" />
  {#each spools as { x, width, slot }, i}
    {const dock = $derived(34 + pitch * (i + 0.5))}
    <path
      d="M{x + width / 2} {lid + 8}C{x + width / 2} {lid + 46} {dock} {lid + 40} {dock} {lid + 84}"
      fill="none"
      stroke={slot?.loaded ? slot.hex[0] : "#59626c"}
      stroke-opacity={slot?.loaded ? 0.8 : 0.6}
      stroke-width="2.5"
    />
  {/each}
  <rect x="110" y={lid - 5} width="60" height="9" rx="3" fill="#aab3bd" />

  <!-- the printer -->
  <rect x="24" y={height - 12} width="44" height="12" rx="4" fill="#111" />
  <rect x="212" y={height - 12} width="44" height="12" rx="4" fill="#111" />
  <rect x="2" y={seam} width="276" height={height - seam - 7} rx="9" fill="url(#{id}b)" />
  <path d="M8 {seam + 0.75}h264" stroke="#fff" stroke-opacity=".5" stroke-width="1.5" />
  <rect x="20" y={door.top} width="240" height={door.bottom - door.top} rx="4" fill="#0b0c0e" />
  <rect x="27" y={door.top + 7} width="226" height={door.bottom - door.top - 14} rx="2" fill="url(#{id}c)" />

  <!-- the docks, each lit where it has a tool -->
  <path d="M27 {door.top + 7}h226v18H27z" fill={on ? "#3c434b" : "#1d2024"} />
  {#each docks as fitted, i}
    {const x = $derived(34 + pitch * (i + 0.5))}
    <rect x={x - 5} y={door.top + 12} width="10" height="4" rx="2" fill={fitted ? "#fff" : "#0b0d10"} />
    {#if fitted && out !== i + 1}
      <rect x={x - 8} y={door.top + 25} width="16" height="24" rx="2.5" fill={on ? "#4d555f" : "#2a2e33"} />
      <circle cx={x} cy={door.top + 36} r="5.5" fill="#14171b" stroke="#c4c9ce" stroke-opacity={on ? 0.6 : 0.25} />
      <path d="M{x - 3} {door.top + 49}h6l-1.5 7h-3z" fill={on ? "#59626e" : "#2a2e33"} />
    {/if}
  {/each}

  <!-- its rail, the head and the bed -->
  <path d="M27 {door.top + 84}h226" stroke={on ? "#4e565f" : "#26292d"} stroke-width="7" />
  <g class={printing ? "hd" : ""}>
    <rect x="118" y={door.top + 68} width="44" height="40" rx="4" fill={on ? "#7d8288" : "#383b3f"} />
    <circle cx="140" cy={door.top + 86} r="13" fill="#15171a" stroke="#c4c9ce" stroke-opacity={on ? 0.8 : 0.3} />
    <path d="M129 {door.top + 108}h22l-7 11h-8z" fill={on ? "#4b5056" : "#232629"} />
    {#if printing}<circle cx="140" cy={door.top + 123} r="3" fill="#ff9a4a" />{/if}
  </g>
  <path d="M40 {bed}h200v9H40z" fill={on ? "#3f4449" : "#2d3034"} />
  <path d="M38 {bed + 9}h204v5H38z" fill="#1f2226" />

  <!-- the touchscreen, standing up over the seam -->
  <rect x="14" y={seam - 40} width="112" height="58" rx="7" fill="#24272a" stroke="#c9cdd1" stroke-width="1.5" />
</svg>
