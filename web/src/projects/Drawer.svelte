<script lang="ts">
  // One drawer of the cart
  import { fileUrl, thumbUrl } from "../lib/api";
  import { GUEST } from "../lib/browser";
  import { dropZone } from "../lib/drop";
  import { day, listed, plural } from "../lib/format";
  import LockIcon from "../lib/LockIcon.svelte";
  import { canMorph } from "../lib/morph";
  import type { Project } from "../types";
  import { addFiles } from "./changes";
  import Glass from "./Glass.svelte";
  import { drawers, openProject } from "./open.svelte";
  import { shotUrl, STATUSES } from "./projects";
  import Bookmark from "./Bookmark.svelte";

  interface Props {
    project: Project;
    /** It's on this cart or one beside it, so its front has to be ready. */
    near: boolean;
  }
  let { project: p, near }: Props = $props();
  let button: HTMLElement;
  /** The picture behind the front, once it has loaded. */
  let model = $state.raw<HTMLImageElement | null>(null);
  let loads = $state(0);
  const loaded = (e: Event) => {
    model = e.currentTarget as HTMLImageElement;
    loads++;
  };
  const behind = $derived(p.cover ? thumbUrl(p.cover) : p.picture && !p.photo ? fileUrl(p.picture) : null);

  function open() {
    const from = button.querySelector<HTMLElement>(".pol img") ?? button.querySelector<HTMLElement>(".in img");
    if (!canMorph()) return openProject(p.id);
    // The drawer slides open first
    drawers.open = p.id;
    setTimeout(() => openProject(p.id, { from }), 170);
  }
  const drop = dropZone(files => GUEST || addFiles(p.id, files));
</script>

<button
  class={["dw", { has: p.photo, open: drawers.open === p.id }]}
  data-p={p.id}
  bind:this={button}
  onclick={open}
  {@attach drop}
>
  <span class="in">
    {#if behind}<img src={behind} alt="" onload={loaded} />{/if}
  </span>
  <span class="ft">
    {#if near}{#key loads}<Glass model={behind ? model : null} photo={!!p.photo} />{/key}{/if}
    {#if p.photo}<span class="pol"><img src={shotUrl(p.photo)} alt="" decoding="async" /></span>{/if}
    <span class="card">
      <b>
        {p.id}{#if p.secret}<LockIcon />{/if}
      </b>
      {#if p.printing}<span class="live">Printing now</span>
      {:else}<span>
          {listed(
            p.count ? plural(p.count, "file") : "Empty",
            p.printed ? "printed " + day(p.printed) : STATUSES[p.status],
          )}
        </span>{/if}
      <!-- a nearly empty spool made it through one of its prints -->
      {#if p.won}<small>Contains<br />magic filament</small>{/if}
    </span>
    {#if p.favorite}<Bookmark kind="cloth" />{/if}
  </span>
</button>
