<script lang="ts">
  // A model that isn't in a project
  import { fileUrl } from "../lib/api";
  import { GUEST } from "../lib/browser";
  import { dialog } from "../lib/dialog.svelte";
  import { day, listed } from "../lib/format";
  import { shop } from "../store.svelte";
  import type { ProjectPart } from "../types";
  import Stage from "../viewer/Stage.svelte";
  import { openInStudio, opensInStudio } from "./changes";
  import FavoriteButton from "./FavoriteButton.svelte";
  import FilamentList from "./FilamentList.svelte";
  import FilePicture from "./FilePicture.svelte";
  import { describePrint, modelName } from "./projects";

  let { path }: { path: string } = $props();
  const f = $derived(shop.projects?.loose?.find(f => f.path === path));
  const parts = $derived<ProjectPart[]>(
    f ? [{ name: modelName(f), versions: [{ ...f, label: "", current: true, changes: [] }] }] : [],
  );

  $effect(() => {
    if (!f) dialog.close(); // moved into a project, or deleted
  });
</script>

{#if f}
  <div class="dh ph">
    <FilePicture file={f} big />
    <div>
      <!-- svelte-ignore a11y_autofocus -->
      <h2 id="dt" tabindex="-1" autofocus>{modelName(f)}</h2>
      <div class="muted">
        {listed(
          f.meta.designer && "by " + f.meta.designer,
          day(f.mtime),
          f.settings.layer_height && f.settings.layer_height + " mm layers",
        )}
      </div>
    </div>
    <div class="phb">
      <FavoriteButton on={f.favorite} target={{ path }} /><button class="btn quiet" onclick={dialog.close}>
        Close
      </button>
    </div>
  </div>
  <div class="pg">
    <div class="pr">
      <Stage {parts} />
      {#if f.filaments.length}<div>
          <h3>Filament</h3>
          <div style="margin-top:8px"><FilamentList filaments={f.filaments} /></div>
        </div>{/if}
      {#if f.prints.length}<div>
          <h3>Prints</h3>
          {#each f.prints as run (run.id)}<div style="font-size:14px;margin-top:5px">{describePrint(run)}</div>{/each}
        </div>{/if}
      <div class="bts">
        {#if !GUEST && opensInStudio(f)}<button class="btn" onclick={() => openInStudio(f)}>
            Open copy in Bambu Studio
          </button>{/if}
        {#if !f.cloud}<a class="btn" href={fileUrl(path)} download>Download</a>{/if}
      </div>
      <small class="muted" style="overflow-wrap:anywhere">{f.name}</small>
    </div>
  </div>
{/if}
