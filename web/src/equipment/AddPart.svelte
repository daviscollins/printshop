<script lang="ts">
  // Adding an accessory: what it is, which one, then how many. It offers Bambu's own hardware,
  // and PartEditor takes over for anything else.
  import { tick, untrack } from "svelte";
  import { post } from "../lib/api";
  import { dialog } from "../lib/dialog.svelte";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { Saver } from "../lib/save.svelte";
  import { openSetup } from "../setup/open";
  import { sums } from "../lib/sum-box";
  import { load, shop } from "../store.svelte";
  import type { Part, PartKind } from "../types";
  import {
    EFFECT_PLATE,
    fieldsOf,
    FLOWS,
    flowsFor,
    hotend,
    HOTEND_MATERIALS,
    HOTEND_SIZES,
    materialsFor,
    owned,
    PATTERNS,
    productsFor,
    soldFor,
    withSize,
    type Flow,
    type HotendChoice,
    type Product,
  } from "./bambu";
  import PartArt, { type PartLook } from "./PartArt.svelte";
  import PartEditor from "./PartEditor.svelte";
  import RackSlots from "./RackSlots.svelte";
  import { isPrinter, partName } from "./parts";
  import { amsKind } from "./setup";
  import { FIRST, modelOf } from "../lib/models";

  const START: { kind: PartKind; name: string; about: string; look: PartLook; title: string }[] = [
    {
      kind: "nozzle",
      name: "Hotend or nozzle",
      about: "Pick a size and material",
      look: { kind: "nozzle", name: "Hotend", material: "Hardened steel" },
      title: "Which hotend?",
    },
    {
      kind: "plate",
      name: "Build plate",
      about: "PEI, SuperTack, 3D Effect",
      look: { kind: "plate", name: "Textured PEI plate", surface: "textured" },
      title: "Which build plate?",
    },
    {
      kind: "gear",
      name: "AMS or printer",
      about: "An AMS, or another printer",
      look: { kind: "gear", name: "AMS 2 Pro" },
      title: "Which one?",
    },
    {
      kind: "care",
      name: "Spare or care",
      about: "Socks, oil, tubes, glue",
      look: { kind: "care", name: "Silicone sock" },
      title: "Which spare?",
    },
  ];

  const TOOL: (typeof START)[number] = {
    kind: "tool",
    name: "Tool",
    about: "For the rack",
    look: { kind: "tool", name: "PrintTool", size: "0.4", material: "Hardened steel" },
    title: "Which tool?",
  };

  let kind = $state<PartKind>();
  let choice = $state<HotendChoice>({ size: "0.4", material: "Hardened steel", flow: "standard" });
  let picked = $state<Product>();
  let qty = $state<number | null>(1);
  /** "on" is in use: on the printer, or set up if it's an AMS. */
  let where = $state<Part["state"] | "on">("here");
  /** Which slot of the rack a tool goes in. */
  let slot = $state("");
  let heading = $state<HTMLElement>();
  const saver = new Saver();

  /** The printer it was opened for. */
  const printer = untrack(() => shop.data?.desk);
  const model = $derived(shop.data?.model);
  /** The AMS units set up, which decide which spares there's a use for. */
  const units = $derived(
    (shop.data?.parts ?? [])
      .filter(p => p.kind === "gear" && p.on && p.state === "here")
      .map(p => amsKind(p.name))
      .filter(Boolean),
  );
  const racks = $derived(!!modelOf(model)?.tools);
  /** What's behind some of them on a printer with a rack. */
  const ABOUT: Partial<Record<PartKind, string>> = {
    plate: "PEI, SuperTack, Engineering",
    care: "Oil, grease, tubes, glue",
  };
  const starts = $derived(racks ? [TOOL, ...START.map(s => ({ ...s, about: ABOUT[s.kind] ?? s.about }))] : START);
  const sold = $derived(soldFor(model || FIRST));
  /** This desk's printer is there, so another one gets a desk of its own. */
  const hasPrinter = $derived(!!shop.data?.parts.some(p => isPrinter(p) && p.on));
  /** A tool going on the printer: there's one of it, and it needs a slot. */
  const goesIn = $derived(kind === "tool" && where === "on");
  const start = $derived(starts.find(s => s.kind === kind));
  const shown = $derived(picked ?? (kind === "nozzle" ? hotend(choice) : undefined));
  const title = $derived(shown ? partName(shown) : (start?.title ?? "Add accessory"));
  const there = $derived(shown ? owned(shop.data?.parts ?? [], shown, model || FIRST) : []);
  const count = (state: Part["state"]) => there.filter(p => p.state === state).reduce((n, p) => n + p.qty, 0);
  const already = $derived(
    [
      count("here") && `${count("here")} on hand`,
      count("ordered") && `${count("ordered")} on the way`,
      count("wishlist") && `${count("wishlist")} on the wishlist`,
    ]
      .filter(Boolean)
      .join(", "),
  );
  const places = $derived<[typeof where, string][]>([
    ["here", kind === "gear" ? "In storage" : kind === "care" ? "Here" : "On the board"],
    // With a rack of tools, a hotend is only on as part of one
    ...(kind === "care" || (kind === "nozzle" && racks)
      ? []
      : [["on", kind === "gear" ? "Set up" : "On the printer"] as [typeof where, string]]),
    ["ordered", "On the way"],
    ["wishlist", "In my dreams"],
  ]);

  /** Changes the step, and tells a screen reader what's on it. */
  async function go(change: () => void) {
    change();
    saver.error = "";
    await tick();
    heading?.focus();
    if (dialog.element) dialog.element.scrollTop = 0;
  }
  const begin = (next: PartKind) =>
    go(() => {
      kind = next;
      where = next === "gear" ? "on" : "here";
    });
  const back = () => go(() => (picked ? (picked = undefined) : (kind = undefined)));
  const other = () => dialog.open(PartEditor, { fresh: { kind: kind ?? "other" } });

  function save(e: SubmitEvent) {
    e.preventDefault();
    if (!picked) return;
    const state = where === "on" ? "here" : where;
    const body = {
      printer,
      ...Object.fromEntries(new FormData(e.currentTarget as HTMLFormElement)),
      ...fieldsOf(shop.data?.parts ?? [], picked, state, model || FIRST),
      state,
      on: where === "on",
      qty: goesIn ? 1 : qty,
    };
    saver.run(
      async () => {
        await post("/api/part", body);
        await load();
        dialog.close();
      },
      state === "wishlist" ? "Added to the wishlist" : "Accessory added",
    );
  }
</script>

{#snippet tile(look: PartLook, name: string, about: string, onclick: () => void)}
  <button type="button" {onclick}>
    <PartArt part={look} />
    <span>
      <b>{name}</b>{#if about}<small>{about}</small>{/if}
    </span>
  </button>
{/snippet}

<div class="dh">
  {#if shown}<span style="line-height:0"><PartArt part={shown} wish={!!picked && where === "wishlist"} /></span>{/if}
  <div>
    <!-- svelte-ignore a11y_autofocus -->
    <h2 id="dt" tabindex="-1" autofocus bind:this={heading}>{title}</h2>
    <div class="muted num" aria-live="polite">
      {#if shown}
        {[shown.material, already && `Already ${already}`].filter(Boolean).join(" · ")}
      {:else if !kind}{model ? `Bambu Lab hardware for your ${model}` : "Set up your printer to see what fits it"}{/if}
    </div>
  </div>
</div>

{#if !model}
  <div class="acts foot">
    <button type="button" class="btn quiet" onclick={other}>Another brand or something else</button>
    <span class="sp"></span>
    <button type="button" class="btn go" onclick={() => openSetup()}>Set up printer</button>
  </div>
{:else if !kind}
  <div class="pick two">
    {#each starts as s (s.kind)}{@render tile(s.look, s.name, s.about, () => begin(s.kind))}{/each}
  </div>
{:else if !picked && kind === "nozzle"}
  <div class="hot">
    <fieldset class="sf">
      <legend>Nozzle size</legend>
      <div class="seg2 opts">
        {#each Object.entries(HOTEND_SIZES) as [size, about]}<label>
            <input
              type="radio"
              name="size"
              value={size}
              checked={choice.size === size}
              onchange={() => (choice = withSize(choice, size, model || FIRST))}
            /><span><b>{size} mm</b><small>{about}</small></span>
          </label>{/each}
      </div>
    </fieldset>
    <fieldset class="sf">
      <legend>Material</legend>
      <div class="seg2 opts">
        {#each Object.entries(HOTEND_MATERIALS).filter(([m]) => sold.materials.includes(m)) as [material, about]}<label>
            <input
              type="radio"
              name="material"
              value={material}
              bind:group={choice.material}
              disabled={!materialsFor(choice.size, model || FIRST).includes(material)}
            /><span><b>{material}</b><small>{about}</small></span>
          </label>{/each}
      </div>
    </fieldset>
    {#if sold.flows.length > 1}
      <fieldset class="sf">
        <legend>Flow</legend>
        <div class="seg2 opts">
          {#each Object.entries(FLOWS).filter(([f]) => sold.flows.includes(f as Flow)) as [flow, name]}<label>
              <input
                type="radio"
                name="flow"
                value={flow}
                bind:group={choice.flow}
                disabled={!flowsFor(choice.size, model || FIRST).includes(flow as Flow)}
              /><span><b>{name}</b></span>
            </label>{/each}
        </div>
      </fieldset>
    {/if}
    <p class="muted">
      {choice.size === "0.2"
        ? "Bambu's 0.2 mm comes in stainless steel with standard flow only."
        : (modelOf(model)?.hotends.note ?? "")}
    </p>
  </div>
{:else if !picked}
  <div class="pick two">
    {#each productsFor(kind, model, units) as p (p.name + p.for_thick)}
      {#if isPrinter(p) && hasPrinter}
        {@render tile(p, "Another printer", "It gets a desk of its own", () => openSetup("new"))}
      {:else}
        {@render tile(p, partName(p), p.about, () => go(() => (picked = { ...p })))}
      {/if}
    {/each}
  </div>
{/if}

{#if !model}
  <!-- nothing of Bambu's to pick from until the printer is known -->
{:else if picked}
  <form id="ed" onsubmit={save}>
    {#if picked.name === EFFECT_PLATE}
      <fieldset class="full sf">
        <legend>Pattern</legend>
        <div class="seg2">
          {#each PATTERNS as pattern}<label>
              <input type="radio" name="finish" value={pattern} bind:group={picked.finish} />{pattern}
            </label>{/each}
        </div>
      </fieldset>
    {/if}
    <fieldset class="full sf">
      <legend>Where is it?</legend>
      <div class="seg2">
        {#each places as [value, name]}<label>
            <input type="radio" name="where" {value} bind:group={where} />{name}
          </label>{/each}
      </div>
    </fieldset>
    {#if goesIn}<RackSlots parts={shop.data?.parts ?? []} {model} bind:slot />
    {:else}<label>
        How many<input type="number" {@attach sums} min="1" max="999" required bind:value={qty} />
      </label>{/if}
    <label>
      Price ($)<input name="price" type="number" {@attach sums} min="0" step="0.01" placeholder="Optional" />
    </label>
    <details class="full more">
      <summary>More details</summary>
      <div>
        <label>Where it's kept<input name="place" list="places" maxlength="60" placeholder="Rack, bin 1" /></label>
        <label>
          Running low at<input name="low" type="number" {@attach sums} min="0" max="999" placeholder="Never" />
        </label>
        <label class="full">Link to buy it<input name="link" type="url" placeholder="https://" /></label>
        <label class="full">Notes<textarea name="note"></textarea></label>
      </div>
    </details>
    <ErrorLine {saver} />
    <div class="acts">
      <button type="button" class="btn" onclick={back}>Back</button>
      <span class="sp"></span>
      <button type="button" class="btn quiet" onclick={dialog.close}>Cancel</button>
      <button class="btn go">Add accessory</button>
    </div>
  </form>
{:else}
  <div class="acts foot">
    {#if kind}<button type="button" class="btn" onclick={back}>Back</button>{/if}
    <button type="button" class="btn quiet" onclick={other}>Another brand or something else</button>
    <span class="sp"></span>
    {#if kind === "nozzle"}
      <button type="button" class="btn go" onclick={() => go(() => (picked = hotend(choice)))}>Next</button>
    {:else}
      <button type="button" class="btn quiet" onclick={dialog.close}>Cancel</button>
    {/if}
  </div>
{/if}
