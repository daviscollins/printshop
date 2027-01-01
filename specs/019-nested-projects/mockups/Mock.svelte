<script lang="ts">
  // Mockup only, shown with ?mock=a or ?mock=b and &view=carts|card|list|pick
  import { dialog } from "../lib/dialog.svelte";
  import { day } from "../lib/format";
  import FilePicture from "../projects/FilePicture.svelte";
  import { modelsOf, STATUSES } from "../projects/projects";
  import { inOrder } from "../projects/search";
  import { shop } from "../store.svelte";
  import type { Project } from "../types";
  import GroupCard from "./GroupCard.svelte";
  import MockCart, { type Group } from "./MockCart.svelte";

  const query = new URLSearchParams((window as any).mockQuery);
  const look = (query.get("mock") === "b" ? "b" : "a") as "a" | "b";
  let view = $state(query.get("view") ?? "carts");

  const PLACES: Record<string, string> = {
    "dice tower": "Games", "chess set": "Games", "marble run": "Games", "gear fidget": "Games",
    "cookie cutters": "Kitchen", "herb markers": "Kitchen",
    "castle pencil cup": "Gifts/For Leo", "lighthouse": "Gifts", "name tags": "Gifts/For Leo",
  };
  const all = $derived(inOrder(shop.projects?.projects ?? []));
  const placeOf = (p: Project) => PLACES[p.id] ?? "";
  const groups = $derived(
    ["Games", "Gifts", "Kitchen"].map(name => {
      const inside = all.filter(p => placeOf(p) === name || placeOf(p).startsWith(name + "/"));
      return { name, inside, count: inside.length } as Group;
    }).filter(g => g.count),
  );
  const top = $derived(all.filter(p => !placeOf(p)));
  const open = (g: Group) =>
    dialog.open(GroupCard, { name: g.name, groups: [], projects: g.inside, look }, { size: "wide" });

  let shown = false;
  $effect(() => {
    if (shown || view !== "card" || !groups.length) return;
    shown = true;
    open(groups[0]);
  });

  let typed = $state("le");
  const matches = $derived(
    all
      .filter(p => (p.id + " " + placeOf(p)).toLowerCase().includes(typed.toLowerCase()))
      .slice(0, 5),
  );
</script>

<div class="finder">
  <div class="tools">
    <input type="search" placeholder="Search projects, files, notes or filament" aria-label="Search projects" />
    <div class="tabs swap" role="group" aria-label="How projects are shown">
      <button aria-label="Carts" aria-selected={view !== "list"} onclick={() => (view = "carts")}>
        <svg viewBox="0 0 20 20"><path d="M3 3h14v4H3zM3 8h14v4H3zM3 13h14v3H3z" /><circle cx="5" cy="18" r="1.5" /><circle cx="15" cy="18" r="1.5" /></svg>
      </button>
      <button aria-label="List" aria-selected={view === "list"} onclick={() => (view = "list")}>
        <svg viewBox="0 0 20 20"><path d="M3 4h2v2H3zM7 4h10v2H7zM3 9h2v2H3zM7 9h10v2H7zM3 14h2v2H3zM7 14h10v2H7z" /></svg>
      </button>
    </div>
  </div>
</div>

{#if view === "list"}
  <section class="sheet">
    <div class="rows">
      {#each all as p (p.id)}
        <div class="row">
          <FilePicture file={modelsOf(p).find(f => f.sha === p.cover)} photo={p.photo} />
          <div>
            <button class="nm">{p.id}</button>
            <small>{placeOf(p).split("/").join(", ")}</small>
          </div>
          <span class="state">{p.printing ? "Printing now" : STATUSES[p.status]}</span>
          <span class="last num">{p.printed ? day(p.printed) : ""}</span>
        </div>
      {/each}
    </div>
  </section>
{:else if view === "pick"}
  <section class="sub2">
    <h2 class="etch">Loose Files</h2>
    <div class="rows">
      <div class="row">
        <div><button class="nm">spool adapter</button><small>Dec 29</small></div>
        <div class="chooser">
          <input aria-label="Move to a project" bind:value={typed} placeholder="Move to a project" />
          <div class="found">
            {#each matches as p, i (p.id)}
              <button class={{ on: i === 0 }}><b>{p.id}</b><small>{placeOf(p).split("/").join(", ")}</small></button>
            {/each}
            <button class="new"><b>New project</b></button>
          </div>
        </div>
        <button class="btn">Download</button>
      </div>
    </div>
    <div class="room"></div>
  </section>
{:else}
  <MockCart {groups} projects={top} {look} opengroup={open} />
{/if}

<style>
  .tools {
    display: flex;
    gap: 10px;
    align-items: stretch;
  }
  .tools input {
    flex: 1;
    min-width: 0;
  }
  .swap {
    margin: 0;
    flex: none;
    align-items: stretch;
  }
  .swap button {
    padding: 7px 14px;
    display: grid;
    place-items: center;
  }
  .swap::before {
    display: none;
  }
  .swap [aria-selected="true"] {
    background: #f4f6f8;
    color: #1b222b;
  }
  .swap svg {
    width: 20px;
    height: 20px;
    fill: currentColor;
  }
  .sheet {
    margin-top: 24px;
  }
  .sheet .row {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) 110px 100px;
  }
  .state,
  .last {
    font-size: 13px;
  }
  .last {
    text-align: right;
    white-space: nowrap;
  }
  .chooser {
    position: relative;
    width: 270px;
    flex: none !important;
  }
  .chooser input {
    box-sizing: border-box;
    width: 100%;
    font: inherit;
    font-size: 15px;
    background: #fff;
    border: 1px solid #5a677a80;
    border-radius: 8px;
    padding: 8px 11px;
    color: #1b222b;
  }
  .found {
    position: absolute;
    z-index: 5;
    top: calc(100% + 6px);
    inset-inline: 0;
    display: grid;
    padding: 5px;
    border-radius: 10px;
    background: #f4f6f8;
    color: #1b222b;
    box-shadow: 0 8px 22px #0006;
  }
  .found button {
    border: 0;
    background: none;
    color: inherit;
    text-align: left;
    padding: 6px 10px;
    border-radius: 7px;
    display: flex;
    justify-content: space-between;
    gap: 10px;
    align-items: baseline;
  }
  .found button.on {
    background: #17606c;
    color: #fff;
  }
  .found small {
    opacity: 0.7;
  }
  .found .new {
    border-top: 1px solid #0002;
    border-radius: 0 0 7px 7px;
  }
  .room {
    height: 290px;
  }
</style>
