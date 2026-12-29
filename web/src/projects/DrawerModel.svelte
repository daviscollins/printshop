<script lang="ts">
  // Which of a project's models shows in its drawer: the one that's clicked here, or else the one that
  // stands for the piece that changed last
  import type { Saver } from "../lib/save.svelte";
  import type { ModelFile, Piece, Project } from "../types";
  import { change } from "./changes";
  import FilePicture from "./FilePicture.svelte";
  import { fileName, fullName } from "./projects";

  let { project, saver }: { project: Project; saver: Saver } = $props();

  const models = $derived(
    project.pieces.flatMap(piece =>
      piece.files.filter(f => f.thumb).map(file => ({ file, name: nameOf(file, piece) })),
    ),
  );
  const chosen = $derived(models.find(m => m.file.drawer)?.file);
  const shown = $derived(chosen ?? models.find(m => m.file.sha === project.cover)?.file);
  let busy = $state(false);

  function nameOf(file: ModelFile, piece: Piece) {
    return project.pieces.length > 1 ? fullName(file, piece) : fileName(file, piece);
  }
  async function choose(file: ModelFile, on: boolean) {
    if (busy) return;
    busy = true;
    await saver.run(
      () => change("/api/project/drawer", { path: file.path, on }),
      on ? "It's in the drawer now" : "Picked automatically now",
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
        <button onclick={() => choose(chosen, false)}>Pick automatically</button>
      {:else}
        Picked automatically
      {/if}
    </div>
  </div>
{/if}
