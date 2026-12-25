<script lang="ts">
  // A project's photos and videos. One of the photos can be the main picture, on the front of the drawer.
  import { fileUrl } from "../lib/api";
  import { GUEST } from "../lib/browser";
  import { stem } from "../lib/format";
  import type { Saver } from "../lib/save.svelte";
  import type { Project, ProjectFile } from "../types";
  import { change } from "./changes";
  import { lightbox } from "./lightbox.svelte";
  import { isVideo, shotUrl } from "./projects";

  let { project, media, saver }: { project: Project; media: ProjectFile[]; saver: Saver } = $props();
  const viewable = $derived(media.filter(f => !f.cloud));
  /** The photo that's being put up or taken down. */
  let busy = $state<string | null>(null);

  function look(e: MouseEvent, f: ProjectFile) {
    if (e.metaKey || e.ctrlKey || e.shiftKey) return; // a new tab or window
    e.preventDefault();
    lightbox.open(viewable, f.path);
  }
  async function toggleMain(f: ProjectFile, isMain: boolean) {
    if (busy) return;
    busy = f.path;
    await saver.run(
      () => change("/api/project/photo", { project: project.id, file: isMain ? "" : f.name }),
      isMain ? "Taken off the drawer" : "It's on the drawer now",
    );
    busy = null;
  }
</script>

<div>
  <h3>{media.some(f => isVideo(f.name)) ? "Photos and videos" : "Pictures"}</h3>
  <div class="pics">
    {#each media as f (f.path)}
      {const isMain = $derived(project.photo?.path === f.path)}
      {const video = $derived(isVideo(f.name))}
      {const name = $derived(stem(f.name))}
      <div class={["shot", { on: isMain }]}>
        {#if f.cloud}
          <!-- svelte-ignore a11y_missing_attribute -->
          <a>In iCloud<br />{name}</a>
        {:else}
          <a
            href={fileUrl(f.path)}
            data-look
            class={{ vid: video }}
            aria-label={video ? "Play " + name : undefined}
            onclick={e => look(e, f)}
          >
            {#if video}
              <span class="film">
                {#if f.shot?.small}<img src={shotUrl(f.shot)} alt="" loading="lazy" decoding="async" />{/if}
              </span>
            {:else}
              <img src={f.shot ? shotUrl(f.shot) : fileUrl(f.path)} alt="" loading="lazy" decoding="async" />
            {/if}{name}
          </a>
          {#if !GUEST && !video}
            <button aria-pressed={isMain} disabled={busy === f.path} onclick={() => toggleMain(f, isMain)}>
              {#if busy === f.path}{isMain ? "Taking it down" : "Putting it up"}{:else}{isMain
                  ? "Main picture"
                  : "Make main picture"}{/if}
            </button>
          {/if}
        {/if}
      </div>
    {/each}
  </div>
</div>
