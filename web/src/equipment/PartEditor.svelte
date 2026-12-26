<script lang="ts">
  // Changing an accessory, or adding one that isn't Bambu's (AddPart has those). Guests get a short read-only version.
  import { untrack } from "svelte";
  import { post } from "../lib/api";
  import { GUEST } from "../lib/browser";
  import { dialog } from "../lib/dialog.svelte";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { listed } from "../lib/format";
  import { Saver } from "../lib/save.svelte";
  import { load, shop } from "../store.svelte";
  import type { Part } from "../types";
  import PartArt from "./PartArt.svelte";
  import { KINDS, MATERIALS, partState, madeOf, nameFor, partName, SURFACES } from "./parts";

  let { id, fresh = {} }: { id?: string; fresh?: Partial<Part> } = $props();

  // A copy from the moment it was opened, so a refresh in the background can't change what's being typed
  const old = untrack(() => shop.data?.parts.find(p => p.id === id));
  const p: Part = untrack(
    () =>
      old ?? {
        id: "",
        kind: "plate",
        name: "",
        detail: "",
        size: "",
        material: "",
        surface: "",
        finish: "",
        qty: 1,
        low: null,
        state: "here",
        on: false,
        place: "",
        link: "",
        price: null,
        note: "",
        ...fresh,
      },
  );
  const status = old ? partState(old) : "";
  const summary = old
    ? listed(
        madeOf(p),
        p.detail,
        p.qty + { here: " on hand", ordered: " on the way", wishlist: " on the wishlist" }[p.state],
        p.state === "here" && status.toLowerCase(),
      )
    : "";
  const sizes = [...new Set(["0.2", "0.4", "0.6", "0.8", "1", ...(p.size ? [p.size] : [])])];
  const NAMES: Partial<Record<Part["kind"], string>> = {
    gear: "AMS HT",
    care: "Silicone sock",
  };

  let draft = $state({
    kind: p.kind,
    name: p.name,
    detail: p.detail,
    size: p.size,
    material: p.material,
    surface: p.surface,
  });
  let standing = $state(p.state);
  const saver = new Saver();
  let sure = $state(false);
  const nozzle = $derived(draft.kind === "nozzle");
  const plate = $derived(draft.kind === "plate");
  const fallback = $derived(nameFor(draft));
  const holo = $derived(draft.surface === "holographic");
  const finish = $derived(plate && (holo || draft.surface === "textured"));

  const run = (path: string, body: object, message: string) =>
    saver.run(async () => {
      await post(path, body);
      await load();
      dialog.close();
    }, message);
  const change = (body: Partial<Part>, message: string) => run("/api/part", { id, ...body }, message);

  function save(e: SubmitEvent) {
    e.preventDefault();
    // Fields that don't apply are disabled, so they aren't sent
    const fields = Object.fromEntries(new FormData(e.currentTarget as HTMLFormElement));
    const name = draft.name.trim() || fallback;
    run("/api/part", { ...fields, name, ...(old ? { id } : { on: p.on }) }, old ? "Saved" : "Accessory added");
  }
  function remove() {
    if (sure) run("/api/part/delete", { id }, "Deleted");
    else sure = true;
  }
</script>

<div class="dh">
  <span style="line-height:0"><PartArt part={draft} wish={standing === "wishlist"} /></span>
  <div>
    <!-- svelte-ignore a11y_autofocus -->
    <h2 id="dt" tabindex="-1" autofocus>{old ? partName(p) : "Add accessory"}</h2>
    <div class="muted num">{summary}</div>
  </div>
  {#if GUEST}<button class="btn quiet" style="margin-left:auto" onclick={dialog.close}>Close</button>{/if}
</div>

{#if GUEST}
  <dl class="facts">
    <dt>Kind</dt>
    <dd>{KINDS[p.kind]}</dd>
    {#if p.kind === "nozzle"}<dt>Material</dt>
      <dd>{p.material || "Not set"}</dd>
    {:else if p.surface}<dt>Surface</dt>
      <dd>{[SURFACES[p.surface], p.finish].filter(Boolean).join(", ")}</dd>{/if}
    {#if p.place}<dt>Kept in</dt>
      <dd>{p.place}</dd>{/if}
  </dl>
{:else}
  {#if old}
    <div class="quick" style="display:flex;flex-wrap:wrap;gap:9px">
      {#if p.state === "ordered"}
        <button class="btn go" onclick={() => run("/api/part/arrived", { id }, "Marked arrived")}>It arrived</button>
      {:else if p.state === "wishlist"}
        <button class="btn go" onclick={() => change({ state: "ordered" }, "On the way")}>I ordered it</button>
        <button class="btn" onclick={() => run("/api/part/arrived", { id }, "Added to the board")}>I have it</button>
      {:else}
        {#if p.qty}<button class="btn" onclick={() => run("/api/part/use", { id }, "Used one")}>Used one</button>{/if}
        <button class="btn" onclick={() => change({ qty: p.qty + 1 }, "Added one")}>Got another</button>
        {#if p.qty && p.kind === "gear"}
          <button class="btn" onclick={() => change({ on: !p.on }, "Saved")}>
            {p.on ? "Put it in storage" : "It's set up"}
          </button>
        {:else if p.qty && (p.kind === "plate" || p.kind === "nozzle")}
          <button class="btn" onclick={() => change({ on: !p.on }, p.on ? "Back on the board" : "On the printer")}>
            {p.on ? "Take it off the printer" : "Put it on the printer"}
          </button>
        {/if}
      {/if}
      {#if /^https?:/.test(p.link)}<a class="btn" href={p.link} target="_blank" rel="noreferrer noopener">
          {p.state === "wishlist" ? "Buy it" : "Buy again"}
        </a>{/if}
    </div>
  {/if}

  <form id="ed" onsubmit={save}>
    <label>
      Kind<select name="kind" bind:value={draft.kind}>
        {#each Object.entries(KINDS) as [value, name]}<option {value}>{name}</option>{/each}
      </select>
    </label>
    <label>
      Name<input
        name="name"
        bind:value={draft.name}
        required={!fallback}
        maxlength="80"
        placeholder={fallback || NAMES[draft.kind] || "Name"}
      />
    </label>
    <label hidden={!nozzle}>
      Size<select name="size" bind:value={draft.size} disabled={!nozzle} required={nozzle}>
        <option value="">Pick one</option>
        {#each sizes as value}<option {value}>{value} mm</option>{/each}
      </select>
    </label>
    <label hidden={!nozzle}>
      Material<select name="material" bind:value={draft.material} disabled={!nozzle} required={nozzle}>
        <option value="">Pick one</option>
        {#each MATERIALS as value}<option {value}>{value}</option>{/each}
      </select>
    </label>
    <fieldset class="full sf" hidden={!plate}>
      <legend>Surface</legend>
      <div class="seg2">
        {#each Object.entries(SURFACES) as [value, name]}<label>
            <input type="radio" name="surface" {value} bind:group={draft.surface} disabled={!plate} />{name}
          </label>{/each}
      </div>
    </fieldset>
    <label class="full" hidden={!finish}>
      <span>{holo ? "What the holo looks like" : "What the texture is like"}</span><input
        name="finish"
        maxlength="120"
        value={p.finish}
        disabled={!finish}
        placeholder={holo ? "Starry, diamond grid, carbon fiber" : "Coarse gold PEI, dual-texture, leather grain"}
      />
    </label>
    <label>
      Other details<input
        name="detail"
        bind:value={draft.detail}
        maxlength="80"
        placeholder={nozzle ? "High flow" : plate ? "2 pack" : ""}
      />
    </label>
    <label>How many<input name="qty" type="number" min="0" max="999" required value={p.qty} /></label>
    <label>
      Status<select name="state" bind:value={standing}>
        <option value="here">Here</option><option value="ordered">On the way</option><option value="wishlist">
          Wishlist
        </option>
      </select>
    </label>
    <label>
      Running low at<input name="low" type="number" min="0" max="999" placeholder="Never" value={p.low ?? ""} />
    </label>
    <label>Where it's kept<input name="place" list="places" placeholder="Rack, bin 1" value={p.place} /></label>
    <label>Price ($)<input name="price" type="number" min="0" step="0.01" value={p.price ?? ""} /></label>
    <label class="full">Link to buy it<input name="link" type="url" placeholder="https://" value={p.link} /></label>
    <label class="full">Notes<textarea name="note" value={p.note}></textarea></label>
    <ErrorLine {saver} />
    <div class="acts">
      {#if old}<button type="button" class="btn quiet danger" onclick={remove}>
          {sure ? "Delete for good?" : "Delete"}
        </button>{/if}
      <span class="sp"></span>
      <button type="button" class="btn quiet" onclick={dialog.close}>Cancel</button>
      <button class="btn go">{old ? "Save" : "Add accessory"}</button>
    </div>
  </form>
{/if}
