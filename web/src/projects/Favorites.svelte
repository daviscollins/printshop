<script lang="ts">
  import type { Favorite } from "./search";
  import FilePicture from "./FilePicture.svelte";
  import { openLoose, openProject } from "./open.svelte";
  import Ribbon from "./Ribbon.svelte";

  let { favorites }: { favorites: Favorite[] } = $props();

  const open = (f: Favorite) => (f.project ? openProject(f.project, { version: f.path }) : openLoose(f.path!));
</script>

<section style="margin-top:20px">
  <h2 class="etch" style="font:700 19px var(--din)">Favorites</h2>
  <div class="gts">
    {#each favorites as f (f.path ?? f.project)}
      <button class="gt" onclick={() => open(f)}>
        <FilePicture file={f.picture} photo={f.photo} />
        <span><b>{f.name}</b><small>{f.detail}</small></span>
        <Ribbon />
      </button>
    {/each}
  </div>
</section>
