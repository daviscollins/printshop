<script lang="ts">
  // A model that isn't in a project
  import { prefs } from "../lib/prefs.svelte";
  import { fileUrl } from "../lib/api";
  import { GUEST } from "../lib/browser";
  import { dialog } from "../lib/dialog.svelte";
  import { day, listed } from "../lib/format";
  import { shop } from "../store.svelte";
  import type { Piece } from "../types";
  import Stage from "../viewer/Stage.svelte";
  import CardTop from "./CardTop.svelte";
  import { openInStudio, opensInStudio, openWithHelper } from "./changes";
  import FilamentList from "./FilamentList.svelte";
  import FilePicture from "./FilePicture.svelte";
  import { describePrint, modelName } from "./projects";

  let { path }: { path: string } = $props();
  const f = $derived(shop.projects?.loose?.find(f => f.path === path));
  const pieces = $derived<Piece[]>(
    f ? [{ name: modelName(f), files: [{ ...f, label: "", current: false, changes: null }], front: f.path }] : [],
  );

  $effect(() => {
    if (!f) dialog.close(); // moved into a project, or deleted
  });
</script>

{#if f}
  <CardTop favorite={f.favorite} target={{ path }}>
    {#snippet title()}
      <!-- svelte-ignore a11y_autofocus -->
      <h2 id="dt" tabindex="-1" autofocus>{modelName(f)}</h2>
    {/snippet}
    {#snippet picture()}<FilePicture file={f} big />{/snippet}
    <div class="muted">
      {listed(
        f.meta.designer && "by " + f.meta.designer,
        day(f.mtime),
        f.settings.layer_height && f.settings.layer_height + " mm layers",
      )}
    </div>
  </CardTop>
  <div class="pg">
    <div class="pr">
      <Stage {pieces} />
      {#if f.filaments.length}<div>
          <h3>Filament</h3>
          <div style="margin-top:8px"><FilamentList filaments={f.filaments} /></div>
        </div>{/if}
      {#if f.prints.length}<div>
          <h3>Prints</h3>
          {#each f.prints as run (run.id)}<div style="font-size:14px;margin-top:5px">{describePrint(run)}</div>{/each}
        </div>{/if}
      <div class="bts">
        {#if !GUEST && opensInStudio(f) && prefs.helper}
          <button class="btn" onclick={() => openWithHelper(f)}>Open in Bambu Studio</button>
          <button class="btn quiet" onclick={() => openInStudio(f)}>Open a copy</button>
        {:else if !GUEST && opensInStudio(f)}<button class="btn" onclick={() => openInStudio(f)}>
            Open copy in Bambu Studio
          </button>{/if}
        {#if !f.cloud}<a class="btn" href={fileUrl(path)} download>Download</a>{/if}
      </div>
      <small class="muted" style="overflow-wrap:anywhere">{f.name}</small>
    </div>
  </div>
{/if}
