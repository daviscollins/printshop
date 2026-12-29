<script lang="ts">
  // What a spool was printed into: the whole of it as one length of filament, cut where each print took its share.
  import { day, dayOf, grams, plural } from "../lib/format";
  import type { Spool } from "../types";
  import { fill, pastOf } from "./usage";
  import { used } from "./used.svelte";

  let { spool }: { spool: Spool } = $props();
  const past = $derived(pastOf(spool, used.usage));
  const finished = $derived(spool.state === "finished");

  const life = $derived.by(() => {
    const dates = [
      spool.opened && `opened ${dayOf(spool.opened)}`,
      finished && spool.finished && `finished ${dayOf(spool.finished)}`,
    ]
      .filter(Boolean)
      .join(", ");
    const did = [
      past.days && `lasted ${plural(past.days, "day")}`,
      past.wins && `won ${plural(past.wins, "filament chicken")}`,
    ]
      .filter(Boolean)
      .join(" and ");
    return [dates && dates[0].toUpperCase() + dates.slice(1) + ".", did && `It ${did}.`].filter(Boolean).join(" ");
  });
</script>

{#snippet list()}
  <span class="rod" aria-hidden="true">
    {#each past.uses as use, i (i)}<i style:--f={fill(spool.hex, spool.split)} style:--g={use.grams}></i>{/each}
    {#if past.lost}<i class="lost" style:--g={past.lost}></i>{/if}
    {#if past.left}<i class="left" style:--g={past.left}></i>{/if}
  </span>
  <ul>
    {#each past.uses as use, i (i)}
      <li><span>{use.name}</span><span>{day(use.at)}</span><span class="num">{grams(use.grams)}</span></li>
    {/each}
    {#if past.lost}<li class="rest">
        <span>Not recorded</span><span></span><span class="num">{grams(past.lost)}</span>
      </li>{/if}
    {#if past.left}<li class="rest">
        <span>Left on the spool</span><span></span><span class="num">{grams(past.left)}</span>
      </li>{/if}
  </ul>
{/snippet}

{#if finished && (past.uses.length || life)}
  <section class="past">
    <h3>What became of it</h3>
    {#if life}<p>{life}</p>{/if}
    {#if past.uses.length}{@render list()}{/if}
  </section>
{:else if past.uses.length}
  <details class="past">
    <summary>What it was printed into <span>{grams(past.recorded)}</span></summary>
    {@render list()}
  </details>
{/if}
