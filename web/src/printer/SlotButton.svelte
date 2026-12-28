<script lang="ts">
  // Around what's written for an AMS slot: clicking opens its spool, or the "Which spool?" card for one that isn't known
  import type { Snippet } from "svelte";
  import { pickUp } from "../filament/pick-up.svelte";
  import SlotCard from "../filament/SlotCard.svelte";
  import { entered, left } from "../lib/back";
  import { GUEST } from "../lib/browser";
  import type { Slot, Spool } from "../types";

  let {
    slot,
    spool,
    className,
    children,
  }: { slot: Slot; spool: Spool | undefined; className: string; children: Snippet } = $props();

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
  <div class={className}>{@render children()}</div>
{:else if spool}
  <button class={className} onclick={() => pickUp(spool)}>
    {@render children()}{#if slot.feeding}<span class="sr">Printing from it now</span>{/if}
  </button>
{:else}
  <button class={className} popovertarget={GUEST ? undefined : "slot-" + slot.id} style:anchor-name="--slot-{slot.id}">
    {@render children()}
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
