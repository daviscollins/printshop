<script lang="ts">
  import { openSetup } from "./setup/open";
  import { onMount } from "svelte";
  import Desk from "./desk/Desk.svelte";
  import { lamp } from "./desk/lamp.svelte";
  import { deskFor, explains } from "./desk/minimal";
  import MinimalDesk from "./desk/MinimalDesk.svelte";
  import Whimsy from "./desk/Whimsy.svelte";
  import Equipment from "./equipment/Equipment.svelte";
  import Filament from "./filament/Filament.svelte";
  import { loadUsage, maySeeUsage, openUsage } from "./filament/used.svelte";
  import { USAGE_URL } from "./lib/address";
  import { GUEST, replay, storage } from "./lib/browser";
  import { dialog } from "./lib/dialog.svelte";
  import DialogHost from "./lib/DialogHost.svelte";
  import { ignoreDrop } from "./lib/drop";
  import { endedOf, jobToTell } from "./lib/desks";
  import { modelOf } from "./lib/models";
  import { prefs } from "./lib/prefs.svelte";
  import ToastHost from "./lib/ToastHost.svelte";
  import { titleOf } from "./printer/progress";
  import MinimalPanel from "./printer/MinimalPanel.svelte";
  import PrinterPanel from "./printer/PrinterPanel.svelte";
  import { lightbox } from "./projects/lightbox.svelte";
  import LightboxHost from "./projects/LightboxHost.svelte";
  import { followOldLink, openFromUrl } from "./projects/open.svelte";
  import { makePreviews } from "./projects/previews";
  import Projects from "./projects/Projects.svelte";
  import { watchFold } from "./shell/fold";
  import { steady } from "./desk/steady.svelte";
  import DeskTray from "./shell/DeskTray.svelte";
  import Footer from "./shell/Footer.svelte";
  import Header from "./shell/Header.svelte";
  import Tabs from "./shell/Tabs.svelte";
  import { load, loadCatalog, loadProjects, shop, type Tab } from "./store.svelte";

  const REFRESH = { state: 5000, projects: 8000, hidden: 60_000 };

  let wall: HTMLElement;
  const panels = $state<Partial<Record<Tab, HTMLElement>>>({});

  async function refreshProjects() {
    await loadProjects();
    if (shop.tab === "projects") makePreviews();
  }
  function onvisibilitychange() {
    if (document.hidden) return;
    printEnded = false;
    load();
    refreshProjects();
  }

  // A new installation is offered setup, once. Skipping it leaves the way back in Settings.
  let offered = false;
  $effect(() => {
    if (offered || !shop.data) return;
    offered = true;
    if (!shop.data.model && !GUEST) openSetup();
  });

  onMount(() => {
    watchFold(wall);
    loadCatalog();
    load().then(() => {
      if (location.pathname !== USAGE_URL || dialog.isOpen) return;
      shop.showTab("filament"); // so closing the card leaves the plain tab behind
      if (maySeeUsage()) loadUsage().then(() => openUsage());
    });
    refreshProjects().then(openFromUrl);
    const timers = [
      setInterval(() => document.hidden || load(), REFRESH.state),
      setInterval(() => document.hidden || refreshProjects(), REFRESH.projects),
      setInterval(() => document.hidden && shop.data?.printers.some(p => p.printer.job) && load(), REFRESH.hidden),
    ];
    return () => timers.forEach(clearInterval);
  });

  // The browser tab shows how the print is going, also while another one is in front
  const wasPrinting = new Set<string>();
  let printEnded = $state(false);
  $effect(() => {
    const printers = shop.sent?.printers ?? [];
    const ended = endedOf(wasPrinting, printers);
    if (ended.length && document.hidden) printEnded = true;
    for (const id of ended) wasPrinting.delete(id);
    for (const p of printers) if (p.printer.status === "online" && p.printer.job) wasPrinting.add(p.id);
  });
  $effect(() => {
    document.title = titleOf(jobToTell(shop.data), printEnded);
  });

  /** "/" goes to the search box of the open tab. */
  function onkeydown(e: KeyboardEvent) {
    if (e.key !== "/" || e.metaKey || e.ctrlKey || e.altKey || dialog.isOpen || lightbox.element?.open) return;
    if ((e.target as Element).closest("input, textarea, select")) return;
    const search = panels[shop.tab]?.querySelector<HTMLElement>("input[type=search]");
    if (!search) return;
    e.preventDefault();
    search.focus();
  }

  // A tab that was just picked eases in
  let shownTab = shop.tab;
  $effect(() => {
    const panel = panels[shop.tab];
    if (shop.tab !== shownTab && panel && !prefs.still) replay(panel, "turn");
    shownTab = shop.tab;
  });

  // Until the printer is known, the desk is the one from last time
  const model = $derived(modelOf(shop.data?.model));
  const lastDesk = storage.get("deskLast") === "minimal" ? "minimal" : "standard";
  const desk = $derived(shop.data ? deskFor(prefs.desk, model?.tools ?? 0) : (prefs.desk ?? lastDesk));
  $effect(() => {
    if (shop.data) storage.set("deskLast", desk);
  });
  $effect(() => {
    if (!model || dialog.card || !explains(prefs.desk, model.tools, prefs.toldOfDesk, GUEST)) return;
    prefs.tellOfDesk();
    dialog.open(Whimsy, { model });
  });

  // The stylesheets go by these
  $effect.pre(() => {
    document.documentElement.dataset.lamp = lamp.on ? "on" : "off";
    document.documentElement.dataset.desk = desk;
    document.documentElement.dataset.motion = prefs.motion;
    document.documentElement.dataset.sparkles = prefs.has("sparkles") ? "on" : "off";
  });

  // With several printers, the mat doesn't change size from one to the next
  let onDesk = $state<HTMLElement>();
  const height = $derived(steady.heightFor(shop.data?.printers.map(p => p.id) ?? []));
  $effect(() => {
    const id = shop.data?.desk;
    if (onDesk && id) return steady.follow(onDesk, id);
  });

  /** What the text fields suggest. */
  const suggestions = $derived.by(() => {
    const spools = shop.data?.spools ?? [];
    const sorted = (values: string[]) => [...new Set(values.filter(Boolean))].sort();
    return {
      places: sorted(spools.map(s => s.place)),
      lines: sorted([...shop.catalog, ...spools].map(s => s.line)),
      brands: sorted(["Bambu Lab", ...spools.map(s => s.brand)]),
    };
  });
</script>

<svelte:document {onvisibilitychange} />
<svelte:window ondragover={ignoreDrop} ondrop={ignoreDrop} {onkeydown} onhashchange={followOldLink} />

{#if desk === "minimal"}
  <MinimalDesk>
    <DeskTray />
    <div id="printer" role="region" aria-label="Printer">
      {#if shop.data}<MinimalPanel printer={shop.data.printer} spools={shop.data.spools} />{/if}
    </div>
  </MinimalDesk>
{:else}
  <Desk>
    <Header />
    <DeskTray />
    <div
      id="printer"
      role="region"
      aria-label="Printer"
      style:min-height={height ? `${height}px` : undefined}
      bind:this={onDesk}
    >
      {#if shop.data}<PrinterPanel printer={shop.data.printer} spools={shop.data.spools} />{/if}
    </div>
  </Desk>
  <div class="edge"></div>
{/if}
<div class="wall" bind:this={wall}>
  <div class="wrap">
    <Tabs />
    <div
      id="panel-equipment"
      role="tabpanel"
      aria-labelledby="tab-equipment"
      hidden={shop.tab !== "equipment"}
      bind:this={panels.equipment}
    >
      {#if shop.data}<Equipment data={shop.data} />{/if}
    </div>
    <div
      id="panel-projects"
      role="tabpanel"
      aria-labelledby="tab-projects"
      hidden={shop.tab !== "projects"}
      bind:this={panels.projects}
    >
      {#if shop.projects}<Projects list={shop.projects} />{/if}
    </div>
    <div
      id="panel-filament"
      role="tabpanel"
      aria-labelledby="tab-filament"
      hidden={shop.tab !== "filament"}
      bind:this={panels.filament}
    >
      {#if shop.data}<Filament data={shop.data} />{/if}
    </div>
    {#if shop.data}<Footer site={shop.data.site} />{/if}
  </div>
</div>

<DialogHost />
<LightboxHost />
{#each Object.entries(suggestions) as [id, values] (id)}
  <datalist {id}>
    {#each values as value (value)}<option {value}></option>{/each}
  </datalist>
{/each}
<ToastHost />
