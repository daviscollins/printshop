<script lang="ts">
  // The shelves, row by row
  import { kilograms, plural } from "../lib/format";
  import type { Spool } from "../types";
  import Item from "./Item.svelte";
  import { bestFit, inOrder, oneShelf, spotsIn } from "./layout";
  import { isLong, shelfName, shelvesOf, sorted, type Sort, type Stock } from "./spools";

  interface Props {
    spools: Spool[];
    sort: Sort;
    stock: Stock;
    /** Grams the next print needs. Spools with less are dimmed. */
    need: number;
    /** Spools with this many grams or less are on the edge. */
    edge: number;
  }
  let { spools, sort, stock, need, edge }: Props = $props();

  let width = $state(1192);
  const cols = $derived(spotsIn(width));
  const rows = $derived(isLong(sort) ? [] : (sort === "fit" ? bestFit : inOrder)(shelvesOf(spools, sort), cols));
  const long = $derived(isLong(sort) ? oneShelf(sorted(spools, sort), cols) : []);
</script>

<!-- a hidden tab has no width, which isn't news -->
<div class="tiers" bind:clientWidth={null, (w: number) => w && (width = w)} style:--cols={cols}>
  {#each long as row, i (i)}
    <div class="tier">
      <div class="spots">
        <span class="plank l r"></span>
        {#each row as s (s.id)}<Item {s} {stock} {need} {edge} made={shelfName(s)} />{/each}
      </div>
    </div>
  {/each}
  {#each rows as row, i (i)}
    <div class="tier">
      {#each row as run (run.group.name + run.first)}
        <section class="shelf" style:grid-column="{run.at + 1} / span {run.spools.length}">
          {#if run.first}
            <h2 class="etch">
              {run.group.name}<span class="num">
                {plural(run.group.spools.length, "spool")}, {kilograms(run.group.left)}
              </span>
            </h2>
          {:else}
            <div class="unnamed"></div>
          {/if}
          <div class="spots">
            <span class={["plank", { l: run.at === 0, r: run.at + run.spools.length === cols }]}></span>
            {#each run.spools as s (s.id)}<Item {s} {stock} {need} {edge} />{/each}
          </div>
        </section>
      {/each}
    </div>
  {/each}
</div>
