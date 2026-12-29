<script lang="ts">
  // Which of a project's models shows in its drawer: the one that's clicked here, or else the newest current version
  import type { Saver } from "../lib/save.svelte";
  import type { Project, ProjectPart, Version } from "../types";
  import { change } from "./changes";
  import FilePicture from "./FilePicture.svelte";
  import { versionName } from "./projects";

  let { project, saver }: { project: Project; saver: Saver } = $props();

  const models = $derived(
    project.parts.flatMap(part => part.versions.filter(f => f.thumb).map(file => ({ file, name: nameOf(file, part) }))),
  );
  const chosen = $derived(models.find(m => m.file.drawer)?.file);
  const shown = $derived(chosen ?? models.find(m => m.file.sha === project.cover)?.file);
  let busy = $state(false);

  function nameOf(file: Version, part: ProjectPart) {
    if (project.parts.length === 1) return versionName(file, part);
    return part.versions.length > 1 ? `${part.name}, ${versionName(file, part)}` : part.name;
  }
  async function choose(file: Version, on: boolean) {
    if (busy) return;
    busy = true;
    await saver.run(
      () => change("/api/project/drawer", { path: file.path, on }),
      on ? "It's in the drawer now" : "The drawer follows the current version",
    );
    busy = false;
  }
</script>

{#if models.length > 1}
  <div>
    <h3 id="indrawer">In the drawer</h3>
    <div class="mods" role="group" aria-labelledby="indrawer">
      {#each models as { file, name } (file.path)}
        <button aria-pressed={file === shown} onclick={() => file === chosen || choose(file, true)}>
          <FilePicture {file} />{name}
        </button>
      {/each}
    </div>
    <div class="follow">
      {#if chosen}
        <button onclick={() => choose(chosen, false)}>Follow the current version</button>
      {:else}
        Follows the current version
      {/if}
    </div>
  </div>
{/if}
