<script lang="ts">
  // An AMS from above: its spools, their labels, and the display. A built-in one has two rows of them.
  import { fleckLayers } from "../desk/textures";
  import { NO_COLOR, paint, strand } from "../filament/paint";
  import Aura from "../filament/Aura.svelte";
  import { moodOf } from "../filament/moods";
  import { fullness } from "../filament/spools";
  import { isHex } from "../lib/color";
  import { minutes } from "../lib/format";
  import { shop } from "../store.svelte";
  import type { AmsUnit, LoadedSlot, Look, Spool, Tool } from "../types";
  import { feedsOf, rowsOf, zonesOf } from "./bays";
  import Digits from "./Digits.svelte";
  import SlotLabel from "./SlotLabel.svelte";

  let { unit, spools, tools = [] }: { unit: AmsUnit; spools: Spool[]; tools?: Tool[] } = $props();
  const rows = $derived(
    rowsOf(unit).map(row =>
      row.map(slot => ({ slot, spool: slot.spool ? spools.find(s => s.id === slot.spool) : undefined })),
    ),
  );
  const isSuper = (spool?: Spool) => !!spool && moodOf(spool, shop.data?.settings.edge_g ?? 0) === "super";
  const CORE = 0.35; // of a bay's height, as in the stylesheet

  /** Where the spool in a bay is, for the light behind it. */
  const inBay = (n: number) => (bays: HTMLElement) => {
    const bay = bays.querySelectorAll<HTMLElement>(".bay")[n];
    return {
      x: bay.offsetLeft + bay.offsetWidth / 2,
      y: bay.offsetTop + bay.offsetHeight / 2,
      width: bay.offsetWidth * 0.9 - 13,
      height: bay.offsetHeight * CORE,
      corner: 3,
    };
  };
</script>

{#snippet roll(look: Partial<Look>, full: number)}
  {const p = $derived(paint(look, full))}
  <i class="core"></i><i
    class={["roll", { dk: p.dark, clear: look.clear, glow: p.glow }]}
    style:--glow={p.glow}
    style:--c={p.wound}
    style:--flecks={fleckLayers(p.flecks)}
    style:--h={(p.radius * 2).toFixed(1)}
    style:--sh={p.shine}
  ></i>
{/snippet}

{#snippet air(humidity: number | null, temp: number | null)}
  {#if humidity != null}<div title="Humidity" role="img" aria-label="{Math.round(humidity)}% humidity">
      <Digits value={Math.round(humidity)} ghost={0.09} />%
    </div>{/if}
  {#if temp != null}<div title="Temperature" role="img" aria-label="{Math.round(temp)} degrees">
      <Digits value={Math.round(temp)} ghost={0.09} />°C
    </div>{/if}
{/snippet}

<section class={["ams", unit.slots.length < 2 && "one", unit.built_in && "own"]} style:--n={rows.at(-1)!.length}>
  {#each rows as row, r (r)}
    <div class={["bays", r < rows.length - 1 && "back"]}>
      {#each row as { slot, spool }, n (slot.id)}{#if isSuper(spool)}<Aura
            place={inBay(n)}
            reach={92}
            whole
          />{/if}{/each}
      {#each row as { slot, spool } (slot.id)}
        <div class={["bay", { super: isSuper(spool) }]} data-port={slot.id} data-aside={r < rows.length - 1 || null}>
          {#if slot.loaded && slot.feeding}
            {const p = $derived(paint(spool ?? slot, spool ? fullness(spool) : 1))}
            <i
              class="tail"
              style:--f={p.split ? strand((spool ?? slot).hex) : (slot.hex.find(isHex) ?? NO_COLOR)}
              style:--h={(p.radius * 2).toFixed(1)}
            ></i>{/if}
          {#if slot.loaded}{@render roll(spool ?? slot, spool ? fullness(spool) : 1)}
          {:else if slot.present}{@render roll({}, 1)}{/if}
        </div>
      {/each}
    </div>
    <div class={["face", r < rows.length - 1 && "back"]}>
      {#each row as { slot, spool } (slot.id)}<SlotLabel
          {slot}
          {spool}
          numbered={unit.built_in}
          tool={unit.built_in ? tools.find(t => t.n === slot.n) : undefined}
        />{/each}
    </div>
  {/each}
  <div class="led">
    <h2>{unit.name}</h2>
    {#if unit.feeds}<span>{feedsOf(unit)}</span>{/if}
    {#if unit.drying > 0}<span>Drying, {minutes(unit.drying)} left</span>{/if}
    {@render air(unit.humidity, unit.temp)}
    {#each zonesOf(unit) as zone (zone.name)}
      <div class="zone" role="group" aria-label={zone.name}>
        <span>
          {zone.name}{#if zone.drying > 0}, drying, {minutes(zone.drying)} left{/if}
        </span>
        {@render air(zone.humidity, zone.temp)}
      </div>
    {/each}
  </div>
</section>
