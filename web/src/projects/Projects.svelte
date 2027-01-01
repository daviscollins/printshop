<script lang="ts">
  // The Projects tab: search, favorites, the drawer cart or the list, and whatever isn't in a project yet
  import { fileUrl } from "../lib/api";
  import { GUEST, replay } from "../lib/browser";
  import { prefs } from "../lib/prefs.svelte";
  import { dialog } from "../lib/dialog.svelte";
  import { day, listed, plural, searchWords } from "../lib/format";
  import { attempt } from "../store.svelte";
  import type { ProjectFile, ProjectList, PrintRun } from "../types";
  import Cart from "./Cart.svelte";
  import { change } from "./changes";
  import { fileChoices, projectChoices } from "./choose";
  import Chooser from "./Chooser.svelte";
  import FavoriteButton from "./FavoriteButton.svelte";
  import Favorites from "./Favorites.svelte";
  import FilePicture from "./FilePicture.svelte";
  import { inWords, itemOf, itemsIn, nameOf } from "./groups";
  import NewProject from "./NewProject.svelte";
  import { openLoose } from "./open.svelte";
  import { describePrint, modelName } from "./projects";
  import LongList from "./LongList.svelte";
  import { favoritesOf, inOrder, matchesProject, statusFilters, type StatusFilter } from "./search";

  let { list }: { list: ProjectList } = $props();
  let search = $state("");
  let picked = $state<StatusFilter>("all");
  let at = $state(0);
  let results = $state<HTMLElement>();

  const words = $derived(searchWords(search));
  const projects = $derived(inOrder(list.projects ?? []));
  const filters = $derived(statusFilters(projects));
  // The picked filter can disappear, for example when the last finished project is reopened
  const filter = $derived(filters.some(f => f.id === picked) ? picked : "all");
  const found = $derived(projects.filter(p => (filter === "all" || p.status === filter) && matchesProject(p, words)));
  const favorites = $derived(list.on && filter === "all" ? favoritesOf(list, words) : []);
  const browsing = $derived(filter === "all" && !words.length);
  /** Groups are for looking around. What was looked for shows by itself, from wherever it is. */
  const items = $derived(browsing ? itemsIn(projects) : found.map(itemOf));

  function pick(id: StatusFilter) {
    picked = id;
    at = 0;
    if (results && !prefs.still) replay(results, "turn");
  }

  function showAll() {
    search = "";
    pick("all");
  }

  const move = (path: string, project: string) =>
    attempt(async () => {
      await change("/api/project/move", { path, project });
      return "Moved to " + nameOf(project);
    });
  const assign = (print: PrintRun, path: string) =>
    attempt(async () => {
      await change("/api/project/print", { id: print.id, path });
      return "Saved";
    });

  const moveToNew = (f: ProjectFile) => dialog.open(NewProject, { then: id => move(f.path, id) });
  const choices = $derived(projectChoices(projects));
  const VIEWS = [
    {
      listed: false,
      name: "Carts",
      icon: "M2.5 2.5h15v3.8h-15zM2.5 7.3h15v3.8h-15zM2.5 12.1h15v3.1h-15zM4.5 16.2h2.6v2.3H4.5zM12.9 16.2h2.6v2.3h-2.6z",
    },
    {
      listed: true,
      name: "List",
      icon: "M2.5 4h2.4v2H2.5zM7 4h10.5v2H7zM2.5 9h2.4v2H2.5zM7 9h10.5v2H7zM2.5 14h2.4v2H2.5zM7 14h10.5v2H7z",
    },
  ];
</script>

<div class="finder">
  <div class="tools">
    <div class="sought">
      <input
        type="search"
        placeholder="Search projects, files, notes or filament"
        aria-label="Search projects"
        bind:value={search}
        oninput={() => (at = 0)}
      />
      <span role="status">{browsing ? "" : `${found.length} found`}</span>
    </div>
    <div class="swap" role="group" aria-label="How projects are shown">
      {#each VIEWS as view (view.name)}
        <button
          aria-label={view.name}
          title={view.name}
          aria-pressed={prefs.listed === view.listed}
          onclick={() => (prefs.listed = view.listed)}
        >
          <svg viewBox="0 0 20 20" aria-hidden="true"><path d={view.icon} /></svg>
        </button>
      {/each}
    </div>
  </div>
  {#if filters.length}
    <div class="chips">
      {#each filters as f (f.id)}<button class="chip" aria-pressed={f.id === filter} onclick={() => pick(f.id)}>
          {f.label}
        </button>{/each}
    </div>
  {/if}
</div>

<div id="plist" bind:this={results}>
  {#if !list.on}
    <div class="bnr" style="margin-top:20px">
      <span>
        Projects read the 3D Prints folder in iCloud Drive. To connect it, run this in Terminal on the Mac running
        printshop: <b> ~/printshop/setup.sh </b>
      </span>
    </div>
  {:else}
    {#if list.error}<div class="bnr" style="margin-top:18px"><span>{list.error}</span></div>{/if}
    {#if list.cloud}
      <div class="bnr" style="margin-top:18px">
        <span>
          {plural(list.cloud, "file")}
          {list.cloud === 1 ? "is" : "are"} only in iCloud, so printshop can't read {list.cloud === 1 ? "it" : "them"}.
          In Finder on the Mac running printshop, right-click <b>3D Prints</b> in iCloud Drive and choose
          <b>Keep Downloaded</b>.
        </span>
      </div>
    {/if}
    {#if list.deep.length}
      <div class="bnr" style="margin-top:18px">
        <span>
          {plural(list.deep.length, "folder")} with models {list.deep.length === 1 ? "is" : "are"} too deep to show. Move
          {list.deep.length === 1 ? "it" : "them"} up in Finder:
          <b>{inWords(list.deep[0])}</b>{#if list.deep.length > 1}{" "}and {list.deep.length - 1} more{/if}.
        </span>
      </div>
    {/if}
    {#if favorites.length}<Favorites {favorites} />{/if}
    {#if found.length && prefs.listed}<LongList projects={found} />
    {:else if found.length}<Cart {items} bind:at placed={!browsing} />
    {:else}<p class="none etch">
        {projects.length
          ? "No projects match. "
          : list.ready
            ? "No projects yet. Each folder in 3D Prints becomes one."
            : "Reading your 3D Prints folder"}{#if projects.length}<button class="linkish etch" onclick={showAll}>
            Show all
          </button>{/if}
      </p>{/if}

    {#if browsing && list.loose.length}
      <section class="sub2">
        <h2 class="etch">Loose Files</h2>
        <div class="rows">
          {#each list.loose as f (f.path)}
            <div class="row">
              <FilePicture file={f} />
              <div>
                <button class="nm" onclick={() => openLoose(f.path)}>{modelName(f)}</button><small>
                  {listed(f.meta.designer && "by " + f.meta.designer, day(f.mtime))}
                </small>
              </div>
              {#if !GUEST}
                <Chooser
                  label="Move to a project"
                  about="Move {f.name} to a project"
                  {choices}
                  onchoose={id => move(f.path, id)}
                  other="New project"
                  onother={() => moveToNew(f)}
                />
              {/if}
              <a class="btn" href={fileUrl(f.path)} download>Download</a>
              <FavoriteButton on={f.favorite} target={{ path: f.path }} />
            </div>
          {/each}
        </div>
      </section>
    {/if}
    {#if browsing && list.prints.length}
      <section class="sub2">
        <h2 class="etch">Unmatched Prints</h2>
        <div class="rows">
          {#each list.prints as run (run.id)}
            <div class="row">
              <div><b>{run.name}</b><small>{describePrint(run)}</small></div>
              <Chooser
                label="Choose the file"
                about="Which file {run.name} was"
                choices={fileChoices(projects, run)}
                onchoose={path => assign(run, path)}
                other="None of these"
                onother={() => assign(run, "")}
              />
            </div>
          {/each}
        </div>
      </section>
    {/if}
  {/if}
</div>
