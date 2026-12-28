<script lang="ts">
  // What's written under or beside an AMS slot
  import { spoolName } from "../filament/spools";
  import { grams, listed } from "../lib/format";
  import { isHex } from "../lib/color";
  import type { Slot, Spool, Tool } from "../types";
  import SlotButton from "./SlotButton.svelte";
  import ToolArt from "./ToolArt.svelte";
  import { toolDetails, toolSize } from "./tools";

  let { slot, spool, numbered, tool }: { slot: Slot; spool: Spool | undefined; numbered?: boolean; tool?: Tool } =
    $props();

  /** The color of the filament that's in the tool. */
  const strand = $derived((tool?.outside?.hex ?? (slot.loaded && tool?.from === slot.id ? slot.hex : [])).find(isHex));
</script>

{#snippet number()}
  {#if numbered}<span class="no num">
      <span class="sr">Slot </span><i>{slot.n}</i>{#if tool}
        <ToolArt {tool} filament={strand} />
        <i aria-hidden="true">{tool.size}</i>
        <span class="sr">, tool: {listed(toolSize(tool), toolDetails(tool), tool.printing && "printing now")}</span>
      {/if}
    </span>{/if}
{/snippet}

<SlotButton {slot} {spool} className="tag">
  {@render number()}{#if !slot.loaded}<span>
      {slot.present ? "Not set on the printer" : "Empty"}
    </span>{#if tool?.outside}<b>{tool.outside.line}</b><span>From outside</span>{/if}
  {:else if spool}<b>{spoolName(spool)}</b>{#if spool.line !== spoolName(spool)}<span>{spool.line}</span>{/if}<span
      class="g num"
    >
      {grams(spool.left)}
    </span>
  {:else}<b>{slot.line}</b><span class="o">{slot.tagged ? "Not in library" : "Which spool?"}</span>{/if}
</SlotButton>
