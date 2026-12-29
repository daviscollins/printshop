<script lang="ts">
  import type { Favorite } from "./search";
  import Bookmark from "./Bookmark.svelte";
  import FilePicture from "./FilePicture.svelte";
  import { openLoose, openProject } from "./open.svelte";

  let { favorites }: { favorites: Favorite[] } = $props();

  const open = (f: Favorite) => (f.project ? openProject(f.project, { version: f.path }) : openLoose(f.path!));
</script>

<section class="favs">
  <h2 class="etch">Favorites</h2>
  <div class="gts">
    {#each favorites as f (f.path ?? f.project)}
      <button class="gt" onclick={() => open(f)}>
        <FilePicture file={f.picture} photo={f.photo} />
        <span><b>{f.name}</b><small>{f.detail}</small></span>
        <Bookmark kind="cloth" />
      </button>
    {/each}
  </div>
</section>
