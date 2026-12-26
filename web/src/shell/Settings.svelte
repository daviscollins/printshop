<script lang="ts">
  // What printshop shows. Every change is saved right away.
  import { post } from "../lib/api";
  import { dialog } from "../lib/dialog.svelte";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { Saver } from "../lib/save.svelte";
  import { load, shop } from "../store.svelte";
  import type { Settings } from "../types";

  const saver = new Saver();
  const settings = $derived(shop.data?.settings);

  const send = (path: string, change: object) =>
    saver.run(async () => {
      await post(path, change);
      await load();
    }, "Saved");
  const save = (change: Partial<Record<keyof Settings, unknown>>) => send("/api/settings", change);

  async function setLow(box: HTMLInputElement) {
    if (box.value) await send("/api/low", { low: box.value });
    box.value = String(shop.data?.low ?? ""); // back to what it was if that didn't work
  }

  async function setCost(box: HTMLInputElement) {
    await save({ cost: box.checked });
    box.checked = !!settings?.cost; // back to what it was if that didn't work
  }
</script>

<div class="dh">
  <!-- svelte-ignore a11y_autofocus -->
  <h2 id="dt" tabindex="-1" autofocus>Settings</h2>
</div>
<div class="imp">
  <label class="swt">
    <span>
      <b>Running low under (g)</b><small>When a color has less than this left, counting all its spools.</small>
    </span>
    <input class="amount" type="number" min="0" value={shop.data?.low} onchange={e => setLow(e.currentTarget)} />
  </label>
  <label class="swt">
    <span>
      <b>Cost per print</b><small>Adds what the filament cost to each print of a project. Guests don't see it.</small>
    </span>
    <input type="checkbox" role="switch" checked={settings?.cost} onchange={e => setCost(e.currentTarget)} />
  </label>
  {#if settings?.cost}
    <label class="swt">
      <span>
        <b>Usual price for 1 kg ($)</b><small>For spools that don't have a price of their own.</small>
      </span>
      <input
        class="amount"
        type="number"
        min="0"
        step="0.01"
        placeholder="None"
        value={settings.kg_price ?? ""}
        onchange={e => save({ kg_price: e.currentTarget.value })}
      />
    </label>
  {/if}
  <ErrorLine {saver} />
  <div class="acts"><span class="sp"></span><button class="btn quiet" onclick={dialog.close}>Close</button></div>
</div>
