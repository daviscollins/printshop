<script lang="ts">
  // What's in a group. It's only a folder, so there's nothing to fill in.
  import { GUEST } from "../lib/browser";
  import CloseButton from "../lib/CloseButton.svelte";
  import { dialog } from "../lib/dialog.svelte";
  import { plural } from "../lib/format";
  import { shop } from "../store.svelte";
  import { itemsIn, nameOf } from "./groups";
  import NewProject from "./NewProject.svelte";
  import Place from "./Place.svelte";
  import { inOrder } from "./search";
  import Tile from "./Tile.svelte";

  let { id }: { id: string } = $props();
  const inside = $derived(inOrder((shop.projects?.projects ?? []).filter(p => p.id.startsWith(id + "/"))));
  const items = $derived(itemsIn(inside, id));
  $effect(() => {
    if (!items.length) dialog.close(); // its folder is gone, or has another name
  });
</script>

<div class="ctop">
  <div class="ttl">
    <!-- svelte-ignore a11y_autofocus -->
    <h2 id="dt" tabindex="-1" autofocus>{nameOf(id)}</h2>
  </div>
  <CloseButton />
</div>
<div class="group">
  <div class="where">
    <Place {id} /><span class="muted">{plural(inside.length, "project")}</span>{#if !GUEST}<button
        class="btn"
        onclick={() => dialog.open(NewProject, { group: id }, { over: true })}
      >
        New project
      </button>{/if}
  </div>
  <div class="tiles">
    {#each items as item (item.id)}<Tile {item} />{/each}
  </div>
</div>
