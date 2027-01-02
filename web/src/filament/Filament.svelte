<script lang="ts">
  // The Filament tab: search, filters and shelves
  import { post } from "../lib/api";
  import { GUEST, storage } from "../lib/browser";
  import { plural, searchWords, time } from "../lib/format";
  import { shuffle } from "../lib/morph";
  import { attempt, load, shop } from "../store.svelte";
  import type { State } from "../types";
  import { maySeeUsage } from "./used.svelte";
  import { addSpool } from "./pick-up.svelte";
  import Counter from "./Counter.svelte";
  import FinishRoll from "./FinishRoll.svelte";
  import Wall from "./Wall.svelte";
  import { filtersFor, matches, SORTS, stockOf, toggleFilter, type Sort } from "./spools";

  let { data }: { data: State } = $props();
  let search = $state("");
  let need = $state<number | null>(null);
  const savedSort = storage.get("sort") ?? "";
  let sort = $state<Sort>(savedSort in SORTS ? (savedSort as Sort) : "fit");
  /** The filters that are pressed. */
  let pressed = $state.raw<string[]>([]);

  const stock = $derived(stockOf(data.spools, data.low));
  // A pressed filter can disappear, for example when the last sealed spool gets opened
  // While On the way is pressed, so are the materials that are only coming
  const offered = $derived(
    new Set(
      filtersFor(
        data.spools,
        stock,
        pressed.filter(id => id === "ordered"),
      ).map(f => f.id),
    ),
  );
  const picked = $derived(pressed.filter(id => offered.has(id)));
  const filters = $derived(filtersFor(data.spools, stock, picked));
  const words = $derived(searchWords(search));
  const found = $derived(data.spools.filter(s => matches(s, picked, words, stock)));
  const cloud = $derived(data.cloud);

  /** Lets the spools slide to their new places. */
  function rearrange(change: () => void) {
    if (data.spools.length > 90) return change();
    shuffle(
      () =>
        [...document.querySelectorAll<HTMLElement>("#lib .item")].map(el => [
          "s-" + el.dataset.id,
          el.querySelector<HTMLElement>(".pic")!,
        ]),
      change,
    );
  }

  function resort(by: Sort) {
    storage.set("sort", by);
    rearrange(() => (sort = by));
  }
  function showAll() {
    search = "";
    pressed = [];
  }

  const allArrived = () =>
    attempt(async () => {
      const { arrived } = await post<{ arrived: number }>("/api/order/arrived");
      pressed = pressed.filter(id => id !== "ordered");
      await load();
      return plural(arrived, "spool") + " marked arrived";
    });
  const sync = () =>
    attempt(async () => {
      await post("/api/sync");
      setTimeout(load, 2500);
      return "Syncing with Bambu";
    });
</script>

<div class="over">
  <div>
    <div class="tools" hidden={!data.spools.length}>
      <input
        type="search"
        placeholder="Search color, material, place or note"
        aria-label="Search"
        bind:value={search}
      />
      <label class="need etch">
        Needs <input type="number" min="0" inputmode="numeric" placeholder="0" bind:value={need} /> g
      </label>
      <select aria-label="Sort" bind:value={() => sort, resort}>
        {#each Object.entries(SORTS) as [value, name] (value)}<option {value}>{name}</option>{/each}
      </select>
    </div>
    <div class="chips">
      {#if data.spools.length}
        {#each filters as f (f.id)}
          <button
            class="chip"
            aria-pressed={f.id === "all" ? picked.every(id => id === "ordered") : picked.includes(f.id)}
            onclick={() => rearrange(() => (pressed = toggleFilter(picked, f.id)))}
          >
            {f.label}
          </button>
        {/each}
      {/if}
    </div>
  </div>
  {#if maySeeUsage()}<Counter rev={data.rev} />{/if}
</div>

<main id="lib">
  {#if !GUEST}<FinishRoll spools={data.spools} />{/if}
  {#if picked.includes("ordered") && !GUEST}
    <div class="bnr">
      <span>Spools you load in the AMS are marked as arrived automatically.</span><button
        class="btn"
        onclick={allArrived}
      >
        Mark all arrived
      </button>
    </div>
  {/if}
  {#if found.length}
    <Wall spools={found} {sort} {stock} need={need ?? 0} edge={data.settings.edge_g} />
  {:else}
    {#if data.spools.length}
      <p class="none etch">No spools match. <button class="linkish etch" onclick={showAll}>Show all</button></p>
    {:else}
      <div class="none">
        Spools appear here once the printer or your Bambu account is connected. You can also add them by hand.{#if !GUEST}<br
          /><button class="key y" onclick={() => addSpool()}>Add spool</button>{/if}
      </div>
    {/if}
  {/if}
</main>

{#if !GUEST}
  <footer id="foot">
    <span>
      {#if cloud.status === "off"}Bambu library not connected
      {:else if cloud.status === "syncing"}Syncing with Bambu
      {:else if cloud.status === "ok"}Bambu library synced at {time(cloud.last)}
      {:else}<span class="warn">{cloud.error}</span>{/if}
    </span>
    {#if cloud.status !== "off"}<button class="linkish etch" onclick={sync}>Sync now</button>{/if}
  </footer>
{/if}
