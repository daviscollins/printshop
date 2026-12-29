<script lang="ts">
  // Which spool is in this AMS slot?
  import { post } from "../lib/api";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { grams } from "../lib/format";
  import { Saver } from "../lib/save.svelte";
  import { load, shop } from "../store.svelte";
  import type { LoadedSlot } from "../types";
  import { addSpool } from "./pick-up.svelte";
  import SpoolArt from "./SpoolArt.svelte";
  import { fullness, onHand, spoolName } from "./spools";

  let { slot, close }: { slot: LoadedSlot; close: () => void } = $props();
  const saver = new Saver();
  /** The printer the card was opened for. */
  const printer = shop.data?.desk;

  // Spools of the same material first
  const alike = (type: string) => Number(type.slice(0, 3) === slot.type.slice(0, 3));
  const choices = $derived(
    (shop.data?.spools ?? [])
      .filter(s => onHand(s) && !s.tagged && !s.loaded)
      .sort((a, b) => alike(b.type) - alike(a.type)),
  );

  const send = (path: string, body: object) =>
    saver.run(async () => {
      await post(path, { printer, slot: slot.id, ...body });
      await load();
      close();
    }, "Saved");
  function addNew() {
    close();
    addSpool({
      brand: "",
      line: slot.line,
      type: slot.type,
      color: "",
      hex: slot.hex,
      clear: slot.clear,
      total: 1000,
      left: 1000,
      state: "open",
    });
  }
</script>

<div class="dh">
  <SpoolArt look={slot} />
  <div>
    <h2 id="slot-{slot.id}-title">{slot.label}</h2>
    <div class="muted">
      {slot.tagged
        ? "This spool was deleted from printshop."
        : `The printer says ${slot.line}, with no Bambu tag. Which spool is it?`}
    </div>
  </div>
</div>
<div class="pick">
  {#if slot.tagged}
    <button onclick={() => send("/api/restore", {})}>Add it back to the library</button>
  {:else}
    {#each choices as s (s.id)}
      <button onclick={() => send("/api/slot", { spool: s.id })}>
        <SpoolArt look={s} full={fullness(s)} /><span>
          <b>{spoolName(s)}</b><br /><span class="muted num">
            {[s.brand, s.line].filter(Boolean).join(" ")}, {grams(s.left)}
          </span>
        </span>
      </button>
    {/each}
    <button onclick={addNew}>Add a new spool</button>
  {/if}
  <ErrorLine {saver} />
</div>
