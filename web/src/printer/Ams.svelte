<script lang="ts">
  // An AMS from above: its spools, their labels, and the display
  import { pickUp } from "../filament/pick-up.svelte";
  import { paint } from "../filament/paint";
  import SlotCard from "../filament/SlotCard.svelte";
  import { fullness, spoolName } from "../filament/spools";
  import { GUEST } from "../lib/browser";
  import { entered, left } from "../lib/back";
  import { grams, minutes } from "../lib/format";
  import type { AmsUnit, LoadedSlot, Look, Spool } from "../types";
  import Digits from "./Digits.svelte";

  let { unit, spools }: { unit: AmsUnit; spools: Spool[] } = $props();
  const slots = $derived(
    unit.slots.map(slot => ({ slot, spool: slot.spool ? spools.find(s => s.id === slot.spool) : undefined })),
  );

  /** The slot whose "Which spool?" card is open. */
  let asking = $state<string | null>(null);
  const layers: Record<string, { close: () => void }> = {};

  /** Gives the open card its own step back, like everything else that opens over the page. */
  function ontoggle(e: ToggleEvent, id: string) {
    const el = e.currentTarget as HTMLElement;
    const layer = (layers[id] ??= { close: () => el.hidePopover() });
    if (e.newState === "open") {
      asking = id;
      entered(layer);
    } else {
      if (asking === id) asking = null;
      left(layer);
    }
  }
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
    {#each slots as { slot, spool } (slot.id)}
      <div class="bay">
        {#if slot.loaded}{@render roll(spool ?? slot, spool ? fullness(spool) : 1)}
        {:else if slot.present}{@render roll({}, 1)}{/if}
      </div>
    {/each}
  </div>
  <div class="face">
    {#each slots as { slot, spool } (slot.id)}
      {#if !slot.loaded}
        <div class="tag"><span>{slot.present ? "Not set on the printer" : "Empty"}</span></div>
      {:else if spool}
        <button class="tag" onclick={() => pickUp(spool)}>
          <b>{spoolName(spool)}</b>{#if spool.line !== spoolName(spool)}<span>{spool.line}</span>{/if}<span
            class="g num"
          >
            {grams(spool.left)}
          </span>
        </button>
      {:else}
        <button class="tag" popovertarget={GUEST ? undefined : "slot-" + slot.id} style:anchor-name="--slot-{slot.id}">
          <b>{slot.line}</b><span class="o">{slot.tagged ? "Not in library" : "Which spool?"}</span>
        </button>
      {/if}
    {/each}
  </div>
  {#each slots as { slot, spool } (slot.id)}
    {#if slot.loaded && !spool && !GUEST}
      <div
        popover="auto"
        id="slot-{slot.id}"
        class="pop"
        role="dialog"
        aria-labelledby="slot-{slot.id}-title"
        style:position-anchor="--slot-{slot.id}"
        ontoggle={e => ontoggle(e, slot.id)}
      >
        {#if asking === slot.id}
          <SlotCard {slot} close={() => document.getElementById("slot-" + slot.id)?.hidePopover()} />
        {/if}
      </div>
    {/if}
  {/each}
  <div class="led">
    <h2>{unit.name}</h2>
    {#if unit.drying > 0}<span>Drying, {minutes(unit.drying)} left</span>{/if}
    {#if unit.humidity != null}<div title="Humidity" role="img" aria-label="{Math.round(unit.humidity)}% humidity">
        <Digits value={Math.round(unit.humidity)} ghost={0.09} />%
      </div>{/if}
    {#if unit.temp != null}<div title="Temperature" role="img" aria-label="{Math.round(unit.temp)} degrees">
        <Digits value={Math.round(unit.temp)} ghost={0.09} />°C
      </div>{/if}
  </div>
</section>
