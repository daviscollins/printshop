<script lang="ts">
  // A slot's line on the minimal desk
  import { paint } from "../filament/paint";
  import { fullness, spoolName } from "../filament/spools";
  import { grams } from "../lib/format";
  import type { Slot, Spool, Tool } from "../types";
  import SlotButton from "./SlotButton.svelte";
  import { toolDetails, toolShort } from "./tools";

  let {
    slot,
    spool,
    tool,
    alone,
  }: { slot: Slot; spool: Spool | undefined; tool: Tool | undefined; /** The only one in its unit. */ alone: boolean } =
    $props();
  /** What the tool gets past an empty slot. */
  const outside = $derived(slot.loaded ? null : tool?.outside);
  const paintOf = $derived(spool ?? (slot.loaded ? slot : outside));
  const full = $derived(spool ? Math.max(0, Math.min(1, fullness(spool))) : 1);
  const name = $derived(
    spool
      ? spoolName(spool)
      : slot.loaded
        ? slot.line
        : (outside?.line ?? (slot.present ? "Not set on the printer" : "Empty")),
  );
  const inUse = $derived((slot.loaded && slot.feeding) || tool?.printing);
</script>

<SlotButton {slot} {spool} className={inUse ? "mslot on" : "mslot"}>
  {#if !alone}<b class="n num"><span class="sr">Slot </span>{slot.n}</b>{/if}
  <span class="lvl">
    {#if paintOf}<i style:background={paint(paintOf).wound} style:height="{full * 100}%"></i>{/if}
  </span>
  <span class="what">
    <b class={{ vacant: !paintOf }}>{name}</b>
    {#if outside}<span>From outside</span>
    {:else if tool?.outside}<span>{tool.outside.line}, from outside</span>
    {:else if spool && spool.line !== name}<span>{spool.line}</span>
    {:else if slot.loaded && !spool}<span class="o">{slot.tagged ? "Not in library" : "Which spool?"}</span>{/if}
  </span>
  <span class="much num">
    {#if spool}<span>{grams(spool.left)}</span>{/if}
    {#if tool}<span class="size">
        <span class="sr">Tool: </span>{toolShort(tool)}<span class="sr">
          {toolDetails(tool)}
        </span>
      </span>{/if}
  </span>
</SlotButton>
