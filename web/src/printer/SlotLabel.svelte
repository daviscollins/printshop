<script lang="ts">
  // What's written under or beside an AMS slot, and the "Which spool?" card for one that isn't known
  import { pickUp } from "../filament/pick-up.svelte";
  import SlotCard from "../filament/SlotCard.svelte";
  import { spoolName } from "../filament/spools";
  import { GUEST } from "../lib/browser";
  import { entered, left } from "../lib/back";
  import { grams } from "../lib/format";
  import type { Slot, Spool } from "../types";

  let { slot, spool }: { slot: Slot; spool: Spool | undefined } = $props();

  let asking = $state(false);
  const layer = { close: () => document.getElementById("slot-" + slot.id)?.hidePopover() };

  /** Gives the open card its own step back, like everything else that opens over the page. */
  function ontoggle(e: ToggleEvent) {
    asking = e.newState === "open";
    if (asking) entered(layer);
    else left(layer);
  }
</script>

{#if !slot.loaded}
  <div class="tag"><span>{slot.present ? "Not set on the printer" : "Empty"}</span></div>
{:else if spool}
  <button class="tag" onclick={() => pickUp(spool)}>
    <b>{spoolName(spool)}</b>{#if spool.line !== spoolName(spool)}<span>{spool.line}</span>{/if}<span class="g num">
      {grams(spool.left)}
    </span>{#if slot.feeding}<span class="sr">Printing from it now</span>{/if}
  </button>
{:else}
  <button class="tag" popovertarget={GUEST ? undefined : "slot-" + slot.id} style:anchor-name="--slot-{slot.id}">
    <b>{slot.line}</b><span class="o">{slot.tagged ? "Not in library" : "Which spool?"}</span>
  </button>
  {#if !GUEST}
    <div
      popover="auto"
      id="slot-{slot.id}"
      class="pop"
      role="dialog"
      aria-labelledby="slot-{slot.id}-title"
      style:position-anchor="--slot-{slot.id}"
      {ontoggle}
    >
      {#if asking}<SlotCard {slot} close={layer.close} />{/if}
    </div>
  {/if}
{/if}
