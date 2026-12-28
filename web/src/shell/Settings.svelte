<script lang="ts">
  // How the page looks and moves on this device, then what printshop shows everywhere. Every change is saved right away.
  import { deskFor } from "../desk/minimal";
  import { post } from "../lib/api";
  import { dialog } from "../lib/dialog.svelte";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { modelOf } from "../lib/models";
  import { prefs } from "../lib/prefs.svelte";
  import { Saver } from "../lib/save.svelte";
  import { openSetup } from "../setup/open";
  import { load, shop } from "../store.svelte";
  import type { Settings } from "../types";

  const saver = new Saver();
  const settings = $derived(shop.data?.settings);
  const minimal = $derived(deskFor(prefs.desk, modelOf(shop.data?.model)?.tools ?? 0) === "minimal");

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

  async function setEdge(box: HTMLInputElement) {
    if (box.value) await save({ edge_g: box.value });
    box.value = String(settings?.edge_g ?? ""); // back to what it was if that didn't work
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
{#snippet toggle(name: string, about: string, on: boolean, set: (on: boolean) => void, off = false, sub = false)}
  <label class={["swt", { sub, off }]}>
    <span><b>{name}</b><small>{about}</small></span>
    <input type="checkbox" role="switch" checked={on} disabled={off} onchange={e => set(e.currentTarget.checked)} />
  </label>
{/snippet}

<div class="imp">
  <h3 class="swh">On this device</h3>
  {@render toggle(
    "Reduce motion",
    "No cats or rolling carts, and cards don't fly open.",
    prefs.reduced,
    on => (prefs.motion = on ? "less" : "full"),
  )}
  {#if prefs.reduced}
    {@render toggle(
      "No animations",
      "Nothing on the page moves or fades at all.",
      prefs.still,
      on => (prefs.motion = on ? "none" : "less"),
      false,
      true,
    )}
  {/if}
  {@render toggle(
    "Minimal desk",
    "The print and its spools on one card, without the lamp and loose tools.",
    minimal,
    on => (prefs.desk = on ? "minimal" : "standard"),
  )}
  {#if !minimal}
    {@render toggle("Desk clutter", "The tools left lying on the desk.", prefs.has("clutter"), on =>
      prefs.show("clutter", on),
    )}
    {@render toggle(
      "Cats",
      prefs.reduced ? "Off while motion is reduced." : "Ari and Wyatt, who swat at tools and come for treats.",
      prefs.has("cats") && !prefs.reduced,
      on => prefs.show("cats", on),
      prefs.reduced,
    )}
  {/if}
  {@render toggle("Sparkles", "The sparkles around wishlisted equipment.", prefs.has("sparkles"), on =>
    prefs.show("sparkles", on),
  )}

  <h3 class="swh">On every device</h3>
  <label class="swt">
    <span>
      <b>Running low under (g)</b><small>When a color has less than this left, counting all its spools.</small>
    </span>
    <input class="amount" type="number" min="0" value={shop.data?.low} onchange={e => setLow(e.currentTarget)} />
  </label>
  <label class="swt">
    <span>
      <b>On the edge at (g)</b><small>When a single spool gets nervous. 0 turns that off.</small>
    </span>
    <input class="amount" type="number" min="0" value={settings?.edge_g} onchange={e => setEdge(e.currentTarget)} />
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
  {@render toggle("Usage for guests", "Lets them see how much filament you use.", !settings?.hide_usage, on =>
    save({ hide_usage: !on }),
  )}
  <div class="swt">
    <span>
      <b>Printer and Bambu account</b><small>Change the printer, its access code or your Bambu sign-in.</small>
    </span>
    <button type="button" class="btn" onclick={openSetup}>
      {shop.data?.model ? "Set up again" : "Set up"}
    </button>
  </div>
  <ErrorLine {saver} />
  <div class="acts"><span class="sp"></span><button class="btn quiet" onclick={dialog.close}>Close</button></div>
</div>
