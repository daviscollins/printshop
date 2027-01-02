<script lang="ts">
  // Changing an accessory, or adding one that isn't Bambu's (AddPart has those). Guests get a short read-only version.
  import { untrack } from "svelte";
  import { post } from "../lib/api";
  import { GUEST } from "../lib/browser";
  import { dialog } from "../lib/dialog.svelte";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { listed } from "../lib/format";
  import { Saver } from "../lib/save.svelte";
  import { modelOf, MODELS, plateBed } from "../lib/models";
  import { sums } from "../lib/sum-box";
  import { load, shop } from "../store.svelte";
  import type { ModelId, Part } from "../types";
  import { forText, modelsFor, workedOut } from "./fits";
  import PartArt from "./PartArt.svelte";
  import RackSlots from "./RackSlots.svelte";
  import { misfits } from "./setup";
  import {
    elsewhere,
    hoursOf,
    KINDS,
    MATERIALS,
    fittedCount,
    partState,
    madeOf,
    nameFor,
    partName,
    slotsOf,
    spareOf,
    SURFACES,
  } from "./parts";

  let { id, fresh = {} }: { id?: string; fresh?: Partial<Part> } = $props();

  /** The printer it was opened for. */
  const printer = untrack(() => shop.data?.desk);
  // A copy from the moment it was opened, so a refresh in the background can't change what's being typed
  let old = $state.raw(untrack(() => shop.data?.parts.find(p => p.id === id)));
  const blank = untrack((): Part => ({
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
  }));
  const p = $derived(old ?? blank);
  /** The models of the owner's printers, each once. */
  const models = untrack(() => [...new Set(shop.data?.printers.map(x => x.model as ModelId) ?? [])].filter(Boolean));
  const summary = $derived(
    old
      ? listed(
          madeOf(old),
          old.detail,
          hoursOf(old),
          (old.kind !== "tool" || old.state !== "here") &&
            old.qty + { here: " on hand", ordered: " on the way", wishlist: " on the wishlist" }[old.state],
          old.state === "here" &&
            partState(old, fittedCount(old, shop.data?.parts ?? [], shop.data?.model)).toLowerCase(),
          ...elsewhere(old).map(line => line[0].toLowerCase() + line.slice(1)),
          forText(old, models).replace("For", "for"),
        )
      : "",
  );
  const first = untrack(() => p);
  const sizes = [...new Set(["0.2", "0.4", "0.6", "0.8", "1", ...(first.size ? [first.size] : [])])];
  const NAMES: Partial<Record<Part["kind"], string>> = {
    gear: "AMS HT",
    care: "Silicone sock",
  };

  let draft = $state({
    kind: first.kind,
    name: first.name,
    detail: first.detail,
    size: first.size,
    material: first.material,
    surface: first.surface,
    for_thick: !!first.for_thick,
  });
  /** Where a tool goes in the rack, or "" to leave it out. */
  let position = $state(first.on && first.position ? String(first.position) : "");
  let standing = $state(first.state);
  /** Which of the owner's printers it's for, as far as it's known. */
  const isFor = (part: Pick<Part, "kind" | "name">) => models.filter(m => modelsFor(part)?.includes(m) ?? true);
  let picked = $state<ModelId[]>();
  const saver = new Saver();
  const nozzle = $derived(draft.kind === "nozzle");
  const tool = $derived(draft.kind === "tool");
  const plate = $derived(draft.kind === "plate");
  const kinds = $derived(
    Object.entries(KINDS).filter(([kind]) => kind !== "tool" || tool || !!modelOf(shop.data?.model)?.tools),
  );
  const fallback = $derived(nameFor(draft));
  const holo = $derived(draft.surface === "holographic");
  const finish = $derived(plate && (holo || draft.surface === "textured"));

  const model = $derived(modelOf(shop.data?.model));
  const rack = $derived(slotsOf(shop.data?.parts ?? [], shop.data?.model));
  const count = $derived(model?.tools ?? 0);
  /** Whether a tool can go in this printer's rack: it's here, and made for it. */
  const racks = $derived(tool && standing === "here" && !!count && (!old || (p.fits ?? model?.id) === model?.id));
  /** The slot picked at the top for a tool that's going on, or undefined until it's asked. */
  let slot = $state<string>();
  /** Whether this is an AMS the printer can't take. It's kept in storage, whatever is asked. */
  const misfit = $derived(misfits(draft.kind, draft.name, shop.data?.model));

  const asksFor = $derived(models.length > 1 && !["gear", "tool"].includes(draft.kind));
  const meant = $derived(picked ?? isFor({ ...p, ...draft }));
  /** What to save of it: the models it's for, or null when that's what printshop works out anyway. */
  function choice() {
    const known = workedOut({ ...p, ...draft }) ?? MODELS.map(m => m.id);
    const chosen = MODELS.map(m => m.id).filter(m => (models.includes(m) ? picked!.includes(m) : known.includes(m)));
    return chosen.join() === known.join() ? null : chosen;
  }
  /** Whether a plate is of another size than this printer's bed. */
  const wrongSize = $derived(p.kind === "plate" && !!model && (p.bed ?? "") !== plateBed(model.id));
  /** The only one is on another printer, so putting it on here takes it off there. */
  const takenBy = $derived(!p.on && p.others?.length && !spareOf(p) ? p.others[0].name : "");

  const run = (path: string, body: object, message: string) =>
    saver.run(async () => {
      await post(path, { printer, ...body });
      await load();
      dialog.close();
    }, message);
  /**
   * The buttons at the top. They save at once, but leave the card open if there's something typed below, or if
   * `stay` says it's likely to be pressed again.
   */
  const quick = (path: string, body: object, message: string, stay = false) =>
    saver.run(async () => {
      const before = p;
      await post(path, { printer, id, ...body });
      await load();
      const now = shop.data?.parts.find(x => x.id === id);
      if (!now || (!stay && !dialog.dirty)) return dialog.close();
      if (now.state !== before.state) standing = now.state;
      if (now.on !== before.on) position = now.on && now.position ? String(now.position) : "";
      slot = undefined;
      old = now;
    }, message);
  const change = (body: Partial<Part>, message: string) => quick("/api/part", body, message);

  function putOn(e: SubmitEvent) {
    e.preventDefault();
    change({ on: true, position: Number(slot) }, `In slot ${slot}`);
  }
  function save(e: SubmitEvent) {
    e.preventDefault();
    if (asksFor && picked && !picked.length && !(old && isFor(p).length === 0))
      return void (saver.error = "Pick at least one printer it's for.");
    // Fields that don't apply are disabled, so they aren't sent
    const fields = Object.fromEntries(new FormData(e.currentTarget as HTMLFormElement));
    const name = draft.name.trim() || fallback;
    const done = old ? "Saved" : "Accessory added";
    run(
      "/api/part",
      {
        ...fields,
        name,
        ...(old ? { id } : { on: p.on }),
        ...(asksFor && picked && { for_models: choice() }),
        ...(tool && { for_thick: draft.for_thick, on: racks && !!position }),
      },
      misfit && standing === "here" ? `${done}. Your ${model!.name} can't use it, so it's in storage.` : done,
    );
  }
  function remove() {
    dialog.confirm("Delete this accessory?", "Delete", () => run("/api/part/delete", { id }, "Deleted"));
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
    {#if p.kind === "nozzle" || p.kind === "tool"}<dt>Material</dt>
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
        <button class="btn go" onclick={() => quick("/api/part/arrived", {}, "Marked arrived")}>It arrived</button>
      {:else if p.state === "wishlist"}
        <button class="btn go" onclick={() => change({ state: "ordered" }, "On the way")}>I ordered it</button>
        <button class="btn" onclick={() => quick("/api/part/arrived", {}, "Added to the board")}>I have it</button>
      {:else if p.kind === "tool"}
        {#if p.on}<button class="btn" onclick={() => change({ on: false }, "Off the printer")}>
            Take it off the printer
          </button>
        {:else if racks && slot === undefined}<button class="btn" onclick={() => (slot = "")}>
            Put it on the printer
          </button>
        {:else if racks && slot !== undefined}
          <form class="goes" onsubmit={putOn}>
            <RackSlots parts={shop.data?.parts ?? []} model={shop.data?.model} bind:slot />
            <div class="goesacts">
              <button type="button" class="btn quiet" onclick={() => (slot = undefined)}>Cancel</button>
              <button class="btn go" disabled={!slot}>Put it in</button>
            </div>
          </form>{/if}
      {:else}
        <div class="count" role="group" aria-label="How many you have">
          <button
            class="btn"
            aria-label="Remove one"
            disabled={!p.qty}
            onclick={() => quick("/api/part/use", {}, "Removed one", true)}
          >
            −
          </button>
          <span class="num">{p.qty} on hand</span>
          <button
            class="btn"
            aria-label="Add one"
            onclick={() => quick("/api/part", { qty: p.qty + 1 }, "Added one", true)}
          >
            +
          </button>
        </div>
        {#if p.qty && p.kind === "gear" && !misfit}
          <button class="btn" onclick={() => change({ on: !p.on }, "Saved")}>
            {p.on ? "Put it in storage" : takenBy ? `Move it here from the ${takenBy}` : "It's set up"}
          </button>
        {:else if p.qty && ((p.kind === "plate" && !wrongSize) || (p.kind === "nozzle" && !count))}
          <button class="btn" onclick={() => change({ on: !p.on }, p.on ? "Back on the board" : "On the printer")}>
            {p.on ? "Take it off the printer" : takenBy ? `Move it here from the ${takenBy}` : "Put it on the printer"}
          </button>
        {/if}
      {/if}
      {#if /^https?:/.test(p.link)}<a class="btn" href={p.link} target="_blank" rel="noreferrer noopener">
          {p.state === "wishlist" ? "Buy it" : "Buy again"}
        </a>{/if}
    </div>
  {/if}

  {#if old && misfit}
    <p class="muted misfit">Your {model!.name} can't use this, so it stays in storage.</p>
  {/if}

  <form id="ed" onsubmit={save}>
    <label>
      Kind<select name="kind" bind:value={draft.kind}>
        {#each kinds as [value, name]}<option {value}>{name}</option>{/each}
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
    <label hidden={!nozzle && !tool}>
      Size<select name="size" bind:value={draft.size} disabled={!nozzle && !tool} required={nozzle}>
        <option value="">{tool ? "None" : "Pick one"}</option>
        {#each sizes as value}<option {value}>{value} mm</option>{/each}
      </select>
    </label>
    <label hidden={!nozzle && !tool}>
      Material<select name="material" bind:value={draft.material} disabled={!nozzle && !tool} required={nozzle}>
        <option value="">{tool ? "Not known" : "Pick one"}</option>
        {#each MATERIALS as value}<option {value}>{value}</option>{/each}
      </select>
    </label>
    <label hidden={!racks}>
      Slot in the rack<select name="position" bind:value={position} disabled={!racks}>
        <option value="">Not in the rack</option>
        {#each { length: count } as _, i}
          {const other = $derived(rack[i]?.part)}
          <option value={String(i + 1)}>{i + 1}{other && other.id !== id ? ", taking the other one off" : ""}</option>
        {/each}
      </select>
    </label>
    <label hidden={!tool}>
      Filament<select bind:value={draft.for_thick} disabled={!tool}>
        <option value={false}>1.75 mm</option><option value={true}>2.85 mm</option>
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
    {#if asksFor}
      <fieldset class="full sf">
        <legend>Which printers is it for?</legend>
        <div class="seg2">
          {#each models as value}<label>
              <input
                type="checkbox"
                checked={meant.includes(value)}
                onchange={e => (picked = e.currentTarget.checked ? [...meant, value] : meant.filter(m => m !== value))}
              />{value}
            </label>{/each}
        </div>
      </fieldset>
    {/if}
    <label>
      Other details<input
        name="detail"
        bind:value={draft.detail}
        maxlength="80"
        placeholder={nozzle || tool ? "High flow" : plate ? "2 pack" : ""}
      />
    </label>
    <label hidden={tool}>
      How many<input name="qty" type="number" {@attach sums} min="0" max="999" required value={p.qty} disabled={tool} />
    </label>
    <label>
      Status<select name="state" bind:value={standing}>
        <option value="here">Here</option><option value="ordered">On the way</option><option value="wishlist">
          Wishlist
        </option>
      </select>
    </label>
    <label hidden={tool}>
      Running low at<input
        name="low"
        type="number"
        {@attach sums}
        min="0"
        max="999"
        placeholder="Never"
        value={p.low ?? ""}
        disabled={tool}
      />
    </label>
    <label>Where it's kept<input name="place" list="places" placeholder="Rack, bin 1" value={p.place} /></label>
    <label>
      Price ($)<input name="price" type="number" {@attach sums} min="0" step="0.01" value={p.price ?? ""} />
    </label>
    <label class="full">Link to buy it<input name="link" type="url" placeholder="https://" value={p.link} /></label>
    <label class="full">Notes<textarea name="note" value={p.note}></textarea></label>
    <ErrorLine {saver} />
    <div class="acts">
      {#if old}<button type="button" class="btn quiet danger" onclick={remove}>Delete</button>{/if}
      <span class="sp"></span>
      <button type="button" class="btn quiet" onclick={dialog.close}>Cancel</button>
      <button class="btn go">{old ? "Save" : "Add accessory"}</button>
    </div>
  </form>
{/if}

<style>
  .quick .goes {
    flex: 1 1 100%;
    grid-template-columns: minmax(0, 1fr);
    gap: 12px;
  }
  .goesacts {
    display: flex;
    justify-content: flex-end;
    gap: 9px;
  }
  /* on the same edge as the box above it and the fields below */
  .misfit {
    margin: 12px 24px 14px;
  }
</style>
