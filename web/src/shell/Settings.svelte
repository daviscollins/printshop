<script lang="ts">
  // How the page looks and moves on this device, then what printshop shows everywhere. Every change is saved right away.
  import { deskFor } from "../desk/minimal";
  import { get, post } from "../lib/api";
  import { dialog } from "../lib/dialog.svelte";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { ON_MAC } from "../lib/browser";
  import { listed } from "../lib/format";
  import { installCommand } from "../lib/helper";
  import { modelOf } from "../lib/models";
  import { prefs } from "../lib/prefs.svelte";
  import { Saver } from "../lib/save.svelte";
  import { toast } from "../lib/toast.svelte";
  import { isRunning, nameOf, standing } from "../lib/updates";
  import { saveHours } from "../setup/hours";
  import { openBambu, openSetup } from "../setup/open";
  import { sums } from "../lib/sum-box";
  import { load, shop } from "../store.svelte";
  import { openUpdates } from "./updates";
  import type { PrinterDesk, Settings, SetupView, UpdatesView } from "../types";

  const saver = new Saver();
  const settings = $derived(shop.data?.settings);
  const printers = $derived(shop.data?.printers ?? []);
  let setup = $state.raw<SetupView>();
  get<SetupView>("/api/setup")
    .then(view => (setup = view))
    .catch(() => {});
  const update = $derived(shop.data?.update);
  let updates = $state.raw<UpdatesView>();
  let checking = $state(false);
  const getUpdates = async () => (updates = await get<UpdatesView>("/api/updates"));
  getUpdates().catch(() => {});

  async function checkNow() {
    checking = true;
    await saver.run(async () => {
      try {
        await post("/api/updates/check");
      } finally {
        await Promise.all([getUpdates(), load()]); // also says when one didn't work
      }
      const newest = shop.data?.update?.newest;
      toast(newest ? `printshop ${newest} is available` : "No newer release");
    });
    checking = false;
  }

  const minimal = $derived(deskFor(prefs.desk, modelOf(shop.data?.model)?.tools ?? 0) === "minimal");

  const send = (path: string, change: object) =>
    saver.run(async () => {
      await post(path, change);
      await load();
    }, "Saved");
  const save = (change: Partial<Record<keyof Settings, unknown>>) => send("/api/settings", change);

  /** What goes and what stays, before it's done. */
  function askToDelete({ id, name }: PrinterDesk) {
    dialog.confirm(
      `Delete ${name}? Your spools, accessories and print history stay. If you add it again, its upkeep comes back.`,
      "Delete",
      async () => {
        await saver.run(async () => {
          await post("/api/setup/printer/remove", { printer: id });
          await load();
        }, `${name} deleted`);
        document.getElementById("dt")?.focus(); // the button that had it is gone
      },
    );
  }

  async function setHours(p: PrinterDesk, box: HTMLInputElement) {
    await saveHours(p, box.value, saver);
    // Back to what it was if that didn't work, or isn't sure yet
    box.value = String(printers.find(({ id }) => id === p.id)?.care?.reading?.hours ?? "");
  }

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

  {#if ON_MAC}
    {@render toggle(
      "Open project files in place",
      "Bambu Studio gets the file itself, not a copy. Needs the helper.",
      prefs.helper,
      on => (prefs.helper = on),
    )}
    <div class="swt">
      <span><b>Install the helper</b><small>Paste this into Terminal on this Mac.</small></span>
    </div>
    <code class="command">{installCommand(location.origin)}</code>
  {/if}

  <h3 class="swh">On every device</h3>
  <label class="swt">
    <span>
      <b>Running low under (g)</b><small>When a color has less than this left, counting all its spools.</small>
    </span>
    <input
      class="amount"
      type="number"
      {@attach sums}
      min="0"
      value={shop.data?.low}
      onchange={e => setLow(e.currentTarget)}
    />
  </label>
  <label class="swt">
    <span>
      <b>On the edge at (g)</b><small>When a single spool gets nervous. 0 turns that off.</small>
    </span>
    <input
      class="amount"
      type="number"
      {@attach sums}
      min="0"
      value={settings?.edge_g}
      onchange={e => setEdge(e.currentTarget)}
    />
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
        {@attach sums}
        min="0"
        step="0.01"
        placeholder="None"
        value={settings.kg_price ?? ""}
        onchange={e => save({ kg_price: e.currentTarget.value })}
      />
    </label>
  {/if}
  {@render toggle(
    "Move projects between groups",
    "A project's card then offers its group. Choosing another moves its folder.",
    !!settings?.move_projects,
    on => save({ move_projects: on }),
  )}
  {@render toggle("Usage for guests", "Lets them see how much filament you use.", !settings?.hide_usage, on =>
    save({ hide_usage: !on }),
  )}

  <h3 class="swh">Connections</h3>
  <h4 class="swh2">{printers.length > 1 ? "Printers" : "Printer"}</h4>
  {#each printers as p (p.id)}
    <div class="swt">
      <span>
        <b>{p.name}</b><small>
          {listed(
            p.name !== p.model && modelOf(p.model)?.name,
            p.printer.status === "online"
              ? "Connected"
              : p.printer.status === "off"
                ? "Not set up to connect"
                : "Not connected",
          )}
        </small>
      </span>
      <button type="button" class="btn quiet danger" aria-label="Delete {p.name}" onclick={() => askToDelete(p)}>
        Delete
      </button>
      <button type="button" class="btn" aria-label="Change {p.name}" onclick={() => openSetup(p.id)}>Change</button>
    </div>
    <label class="swt sub">
      <span>
        <b>Hours on its screen</b><small>{modelOf(p.model)?.help?.hours}</small>
      </span>
      <input
        class="amount"
        type="text"
        inputmode="decimal"
        autocomplete="off"
        {@attach sums}
        aria-label="Hours on the screen of {p.name}"
        value={p.care?.reading?.hours ?? ""}
        onchange={e => setHours(p, e.currentTarget)}
      />
    </label>
  {/each}
  <div class="swt">
    <span>
      <b>{printers.length ? "Another printer" : "No printer yet"}</b><small>
        {printers.length ? "It gets a desk of its own." : "Pick yours, and connect it if you like."}
      </small>
    </span>
    <button type="button" class="btn" onclick={() => openSetup("new")}>Add printer</button>
  </div>
  <h4 class="swh2">Account</h4>
  <div class="swt">
    <span>
      <b>Bambu account</b><small>Brings in your filament library and past prints.</small>
    </span>
    <button type="button" class="btn" onclick={openBambu}>{setup?.signed_in ? "Change" : "Sign in"}</button>
  </div>

  {#if update}
    <h3 class="swh">Updates</h3>
    <div class="swt">
      <span>
        <b>{nameOf(update)}</b><small>{standing(update, updates)}</small>
      </span>
      <!-- one button, so the focus stays when a check finds something -->
      <button type="button" class="btn" disabled={checking} onclick={update.newest ? openUpdates : checkNow}>
        {isRunning(update.progress) ? "Show" : update.newest ? "Update" : "Check now"}
      </button>
    </div>
    {@render toggle(
      "Check every day",
      "Asks GitHub for new releases. Nothing is installed by itself.",
      settings?.check_updates !== false,
      on => save({ check_updates: on }),
    )}
  {/if}
  <ErrorLine {saver} />
  <div class="acts"><span class="sp"></span><button class="btn quiet" onclick={dialog.close}>Close</button></div>
</div>
