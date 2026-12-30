<script lang="ts">
  // The Projects tab: search, favorites, the drawer cart, and whatever isn't in a project yet
  import { fileUrl } from "../lib/api";
  import { GUEST, replay } from "../lib/browser";
  import { prefs } from "../lib/prefs.svelte";
  import { dialog } from "../lib/dialog.svelte";
  import { day, listed, plural, searchWords, stem } from "../lib/format";
  import { attempt } from "../store.svelte";
  import type { ProjectFile, ProjectList, PrintRun } from "../types";
  import Cart from "./Cart.svelte";
  import { change } from "./changes";
  import FavoriteButton from "./FavoriteButton.svelte";
  import Favorites from "./Favorites.svelte";
  import FilePicture from "./FilePicture.svelte";
  import NewProject from "./NewProject.svelte";
  import { openLoose } from "./open.svelte";
  import { describePrint, modelName, modelsOf, projectName } from "./projects";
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
      return "Moved to " + project;
    });
  const assign = (print: PrintRun, path: string) =>
    attempt(async () => {
      await change("/api/project/print", { id: print.id, path });
      return "Saved";
    });

  /** Runs what a menu's option stands for, and puts the menu back to its first line. */
  function choose(e: Event & { currentTarget: HTMLSelectElement }, run: (option: HTMLOptionElement) => void) {
    const [option] = e.currentTarget.selectedOptions;
    e.currentTarget.selectedIndex = 0;
    run(option);
  }
  const moveTo = (f: ProjectFile, { dataset }: HTMLOptionElement) => {
    if (dataset.project) move(f.path, dataset.project);
    else dialog.open(NewProject, { then: id => move(f.path, id) });
  };
</script>

<div class="finder">
  <div class="tools">
    <input
      type="search"
      placeholder="Search projects, files, notes or filament"
      aria-label="Search projects"
      bind:value={search}
      oninput={() => (at = 0)}
    />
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
          {plural(list.deep.length, "folder")}
          {list.deep.length === 1 ? "is" : "are"} too deep to show. Move {list.deep.length === 1 ? "it" : "them"} up:
          <b>{list.deep[0]}</b>{#if list.deep.length > 1}{" "}and {list.deep.length - 1} more{/if}.
        </span>
      </div>
    {/if}
    {#if favorites.length}<Favorites {favorites} />{/if}
    {#if found.length}<Cart projects={found} bind:at />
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
                <select aria-label="Move {f.name} to a project" onchange={e => choose(e, option => moveTo(f, option))}>
                  <option>Move to a project</option>
                  <option>New project</option>
                  {#each projects as p (p.id)}<option data-project={p.id}>{projectName(p)}</option>{/each}
                </select>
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
              <select
                aria-label="Which file {run.name} was"
                onchange={e => choose(e, option => assign(run, option.dataset.path ?? ""))}
              >
                <option>Choose the file</option>
                {#each projects as p (p.id)}
                  <optgroup label={projectName(p)}>
                    {#each modelsOf(p) as f (f.path)}<option data-path={f.path}>{stem(f.name)}</option>{/each}
                  </optgroup>
                {/each}
                <option>None of these</option>
              </select>
            </div>
          {/each}
        </div>
      </section>
    {/if}
  {/if}
</div>
