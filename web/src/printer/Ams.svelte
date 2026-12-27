<script lang="ts">
  // An AMS from above: its spools, their labels, and the display
  import { NO_COLOR, paint } from "../filament/paint";
  import Aura from "../filament/Aura.svelte";
  import { moodOf } from "../filament/moods";
  import { fullness } from "../filament/spools";
  import { isHex } from "../lib/color";
  import { minutes } from "../lib/format";
  import { shop } from "../store.svelte";
  import type { AmsUnit, LoadedSlot, Look, Spool } from "../types";
  import Digits from "./Digits.svelte";
  import SlotLabel from "./SlotLabel.svelte";

  const FEEDS = { main: "Main nozzle", auxiliary: "Aux nozzle", both: "Both nozzles" };

  let { unit, spools }: { unit: AmsUnit; spools: Spool[] } = $props();
  const slots = $derived(
    unit.slots.map(slot => ({ slot, spool: slot.spool ? spools.find(s => s.id === slot.spool) : undefined })),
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
    class={["roll", { dk: p.dark, clear: look.clear }]}
    style:--c={p.css}
    style:--h={(p.radius * 2).toFixed(1)}
    style:--sh={p.shine}
  ></i>
{/snippet}

<section class={["ams", unit.slots.length < 2 && "one"]} style:--n={unit.slots.length}>
  <div class="bays">
    {#each slots as { slot, spool }, n (slot.id)}{#if isSuper(spool)}<Aura
          place={inBay(n)}
          reach={92}
          whole
        />{/if}{/each}
    {#each slots as { slot, spool } (slot.id)}
      <div class={["bay", { super: isSuper(spool) }]} data-port={slot.id}>
        {#if slot.loaded && slot.feeding}<i
            class="tail"
            style:--f={slot.hex.find(isHex) ?? NO_COLOR}
            style:--h={(paint(spool ?? slot, spool ? fullness(spool) : 1).radius * 2).toFixed(1)}
          ></i>{/if}
        {#if slot.loaded}{@render roll(spool ?? slot, spool ? fullness(spool) : 1)}
        {:else if slot.present}{@render roll({}, 1)}{/if}
      </div>
    {/each}
  </div>
  <div class="face">
    {#each slots as { slot, spool } (slot.id)}<SlotLabel {slot} {spool} />{/each}
  </div>
  <div class="led">
    <h2>{unit.name}</h2>
    {#if unit.feeds}<span>{FEEDS[unit.feeds]}</span>{/if}
    {#if unit.drying > 0}<span>Drying, {minutes(unit.drying)} left</span>{/if}
    {#if unit.humidity != null}<div title="Humidity" role="img" aria-label="{Math.round(unit.humidity)}% humidity">
        <Digits value={Math.round(unit.humidity)} ghost={0.09} />%
      </div>{/if}
    {#if unit.temp != null}<div title="Temperature" role="img" aria-label="{Math.round(unit.temp)} degrees">
        <Digits value={Math.round(unit.temp)} ghost={0.09} />°C
      </div>{/if}
  </div>
</section>
