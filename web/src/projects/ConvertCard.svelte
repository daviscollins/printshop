<script lang="ts">
  // Says what a project would become as a group, before its files move.
  import { untrack } from "svelte";
  import { post } from "../lib/api";
  import { dialog } from "../lib/dialog.svelte";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { plural } from "../lib/format";
  import { Saver } from "../lib/save.svelte";
  import { loadProjects } from "../store.svelte";
  import FilePicture from "./FilePicture.svelte";
  import { nameOf, partsOf } from "./groups";
  import { openGroup } from "./open.svelte";
  import { findProject, modelsOf } from "./projects";

  let { id }: { id: string } = $props();
  const saver = new Saver();
  // As it was when this opened: what's shown is what happens
  const project = untrack(() => findProject(id)!);
  const parts = partsOf(project);
  const models = modelsOf(project);
  const isMoving = parts.some(part => part.files.some(file => !file.startsWith(part.name + "/")));

  async function convert() {
    const body = { project: id, parts: parts.map(({ name, files }) => ({ name, files })) };
    if (!(await saver.run(() => post("/api/project/convert", body).then(() => true)))) return;
    // The project's card would close this one when its project is gone, so they're closed first
    dialog.closeAll();
    await loadProjects();
    openGroup(id);
  }
</script>

<div class="dh">
  <div>
    <h2 id="dt" tabindex="-1">Convert to group</h2>
    <div class="muted">{nameOf(id)} becomes a group with these projects in it.</div>
  </div>
</div>
<div class="imp fields">
  <ul class="made">
    {#each parts as part (part.name)}
      <li>
        <FilePicture file={models.find(f => f.path === part.front)} />
        <span><b>{part.name}</b><small class="muted">{plural(part.files.length, "file")}</small></span>
      </li>
    {/each}
  </ul>
  <p class="muted">
    {#if project.files.length}Pictures and other files go with {parts[0].name}.{/if}
    What's written about {nameOf(id)} is copied to each.
    {isMoving ? "Files move into new folders in 3D Prints." : "No files move."}
  </p>
  <ErrorLine {saver} />
  <div class="acts">
    <span class="sp"></span><button class="btn quiet" onclick={dialog.close}>Cancel</button><button
      class="btn go"
      onclick={convert}
    >
      Convert
    </button>
  </div>
</div>

<style>
  .made {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 10px;
  }
  li {
    display: grid;
    grid-template-columns: 56px minmax(0, 1fr);
    gap: 12px;
    align-items: center;
    overflow-wrap: anywhere;
  }
  li :global(.mat) {
    width: 56px;
    height: 56px;
  }
  li span {
    display: grid;
  }
  p {
    margin: 0;
  }
</style>
