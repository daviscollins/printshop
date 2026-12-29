<script lang="ts">
  // The Equipment tab: the desk on top, the pegboard below
  import { post } from "../lib/api";
  import { GUEST } from "../lib/browser";
  import { dialog } from "../lib/dialog.svelte";
  import { openSetup } from "../setup/open";
  import { attempt, load } from "../store.svelte";
  import type { Part, State } from "../types";
  import { forText, isOnBoard } from "./fits";
  import PartArt from "./PartArt.svelte";
  import PartEditor from "./PartEditor.svelte";
  import {
    elsewhere,
    hoursOf,
    isOut,
    fittedCount,
    madeOf,
    onNow,
    partName,
    partState,
    pegboard,
    rackOf,
  } from "./parts";
  import Setup from "./Setup.svelte";

  let { data }: { data: State } = $props();
  const coming = $derived(data.parts.filter(p => p.state === "ordered").reduce((n, p) => n + p.qty, 0));
  const printers = $derived(data.printers.map(p => p.model));
  const parts = $derived(data.parts.filter(p => isOnBoard(p, data.model, printers)));
  const board = $derived(pegboard(parts));
  const rack = $derived(rackOf(parts, data.model, data.printer.tools));
  const nozzles = $derived(data.printer.nozzles ?? []);

  const change = (path: string, message: string) =>
    attempt(async () => {
      await post(path, { printer: data.desk });
      await load();
      return message;
    });
</script>

{#snippet tool(p: Part, place = "")}
  {const other = $derived(!!p.fits && p.fits !== data.model)}
  <button
    class={[
      "pgi",
      p.state === "wishlist" ? "wish3" : isOut({ ...p, on: false }, 0) && "gone3",
      p.state === "ordered" && "way3",
    ]}
    onclick={() => dialog.open(PartEditor, { id: p.id })}
  >
    <PartArt part={p} wish={p.state === "wishlist"} />
    {#if p.qty > 1}<span class="n" aria-label="{p.qty} of them">{p.qty}</span>{/if}
    <span class="lb">
      <b>{place || partName(p)}</b>
      {#if place}<small class="mt">{p.name === "PrintTool" && p.size ? `${p.size} mm` : partName(p)}</small>{/if}
      {#each [p.material, p.for_thick && "For 2.85 mm", p.detail, hoursOf(p), other && `For ${p.fits}`, ...elsewhere(p), !place && (partState(p) || (!other && !p.others?.length && "Not in the rack"))] as line}
        {#if line}<small>{line}</small>{/if}
      {/each}
    </span>
  </button>
{/snippet}

{#if coming}
  <div class="bnr">
    <span>{coming} {coming === 1 ? "accessory" : "accessories"} on the way.</span>{#if !GUEST}<button
        class="btn"
        onclick={() => change("/api/part/arrived", "Marked arrived")}
      >
        Mark all arrived
      </button>{/if}
  </div>
{/if}
<Setup {data} {parts} />
<div class="peg">
  {#if !GUEST && data.model && board.length && !parts.some(p => p.kind === "care" || p.kind === "other")}
    <div class="pnow">
      <button class="btn" onclick={() => change("/api/part/kit", "Added")}>
        Add the rest of what came with the {data.model}
      </button>
    </div>
  {/if}
  {#if nozzles.length}<div class="pnow">
      <span>On the printer now: {onNow(nozzles)}</span>
    </div>{/if}
  {#if rack.positions.length || rack.others.length}
    <section class="tools3">
      <h2>Tools</h2>
      <div class="hang">
        {#each rack.positions as { n, part, says } (n)}
          {#if part}
            {@render tool(part, `Tool ${n}`)}
          {:else}
            <div class="pgi gone3">
              <PartArt part={{ kind: "tool", name: "PrintTool" }} />
              <span class="lb"><b>Tool {n}</b><small>{says}</small></span>
            </div>
          {/if}
        {/each}
        {#each rack.others as p (p.id)}{@render tool(p)}{/each}
      </div>
    </section>
  {/if}
  {#each board as section (section.kind)}
    <section>
      <h2>{section.title}</h2>
      <div class="hang">
        {#each section.parts as p (p.id)}
          {const fitted = $derived(fittedCount(p, parts, data.model))}
          {const status = $derived(partState(p, fitted))}
          <button
            class={[
              "pgi",
              p.state === "wishlist" ? "wish3" : isOut(p, fitted) && "gone3",
              p.state === "ordered" && "way3",
            ]}
            onclick={() => dialog.open(PartEditor, { id: p.id })}
          >
            <PartArt part={p} wish={p.state === "wishlist"} />
            {#if p.qty > 1}<span class="n" aria-label="{p.qty} of them">{p.qty}</span>{/if}
            <span class="lb">
              <b>{partName(p)}</b>{#if madeOf(p)}<small class={["mt", p.kind === "nozzle" && !p.material && "warn"]}>
                  {madeOf(p)}
                </small>{/if}{#if forText(p, printers)}<small>{forText(p, printers)}</small>{/if}{#if p.detail}<small>
                  {p.detail}
                </small>{/if}{#if status || p.on}<small class={/low|None/.test(status) ? "warn" : undefined}>
                  {status || `${fitted === 2 ? "Two" : "One"} on the printer`}
                </small>{/if}{#each elsewhere(p) as line}<small>{line}</small>{/each}
            </span>
          </button>
        {/each}
      </div>
    </section>
  {:else}
    <div class="pg0">
      <p>
        {data.model
          ? `Nothing on the board yet. Import an order, add something yourself, or start with what came with the ${data.model}.`
          : "Nothing on the board yet. Set up your printer, import an order or add something yourself."}
      </p>
      {#if !GUEST}<div>
          {#if data.model}
            <button class="btn go" onclick={() => change("/api/part/kit", "Added")}>
              Add what came with the {data.model}
            </button>
          {:else}
            <button class="btn go" onclick={() => openSetup()}>Set up printer</button>
          {/if}
        </div>{/if}
    </div>
  {/each}
</div>
