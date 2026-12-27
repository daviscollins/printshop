<script lang="ts">
  // The Equipment tab: the desk on top, the pegboard below
  import { post } from "../lib/api";
  import { GUEST } from "../lib/browser";
  import { dialog } from "../lib/dialog.svelte";
  import { FIRST, hotendsOf } from "../lib/models";
  import { openSetup } from "../setup/open";
  import { attempt, load } from "../store.svelte";
  import type { State } from "../types";
  import PartArt from "./PartArt.svelte";
  import PartEditor from "./PartEditor.svelte";
  import { isOut, fittedCount, madeOf, onNow, partName, partState, pegboard } from "./parts";
  import Setup from "./Setup.svelte";

  let { data }: { data: State } = $props();
  const coming = $derived(data.parts.filter(p => p.state === "ordered").reduce((n, p) => n + p.qty, 0));
  const board = $derived(pegboard(data.parts));
  const nozzles = $derived(data.printer.nozzles ?? []);

  const change = (path: string, message: string) =>
    attempt(async () => {
      await post(path);
      await load();
      return message;
    });
</script>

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
<Setup {data} />
<div class="peg">
  {#if !GUEST && data.model && board.length && !data.parts.some(p => p.kind === "care" || p.kind === "other")}
    <div class="pnow">
      <button class="btn" onclick={() => change("/api/part/kit", "Added")}>
        Add the rest of what came with the {data.model}
      </button>
    </div>
  {/if}
  {#if nozzles.length}<div class="pnow">
      <span>On the printer now: {onNow(nozzles)}</span>
    </div>{/if}
  {#each board as section (section.kind)}
    <section>
      <h2>{section.title}</h2>
      <div class="hang">
        {#each section.parts as p (p.id)}
          {const fitted = $derived(fittedCount(p, data.parts, data.model))}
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
                </small>{/if}{#if p.kind === "nozzle" && data.model && (p.fits ?? FIRST) !== hotendsOf(data.model)}<small>
                  For {p.fits ?? FIRST}
                </small>{/if}{#if p.detail}<small>{p.detail}</small>{/if}{#if status || p.on}<small
                  class={/low|None/.test(status) ? "warn" : undefined}
                >
                  {status || `${fitted === 2 ? "Two" : "One"} on the printer`}
                </small>{/if}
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
            <button class="btn go" onclick={openSetup}>Set up printer</button>
          {/if}
        </div>{/if}
    </div>
  {/each}
</div>
