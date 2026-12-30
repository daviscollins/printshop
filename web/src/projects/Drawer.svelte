<script lang="ts">
  // One drawer of the cart
  import { fileUrl, thumbUrl } from "../lib/api";
  import { GUEST } from "../lib/browser";
  import { dropZone } from "../lib/drop";
  import { day, listed } from "../lib/format";
  import LockIcon from "../lib/LockIcon.svelte";
  import { canMorph } from "../lib/morph";
  import type { Project } from "../types";
  import { addFiles } from "./changes";
  import Glass from "./Glass.svelte";
  import { drawers, openProject } from "./open.svelte";
  import { contentsOf, shotUrl, STATUSES } from "./projects";
  import Bookmark from "./Bookmark.svelte";
  import Wand from "./Wand.svelte";

  interface Props {
    project: Project;
    /** It's on this cart or one beside it, so its front has to be ready. */
    near: boolean;
  }
  let { project: p, near }: Props = $props();
  let button: HTMLElement;
  /** The picture behind the front, once it has loaded. */
  let model = $state.raw<HTMLImageElement | null>(null);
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
    <!-- Another picture is another element, since glass.ts keeps a copy of each -->
    {#key behind}
      {#if behind}<img src={behind} alt="" onload={e => (model = e.currentTarget as HTMLImageElement)} />{/if}
    {/key}
  </span>
  <span class="ft">
    {#if near}<Glass model={behind ? model : null} photo={!!p.photo} />{/if}
    {#if p.photo}<span class="pol"><img src={shotUrl(p.photo)} alt="" decoding="async" /></span>{/if}
    <span class="card">
      <b>
        {p.id}{#if p.secret}<LockIcon />{/if}
      </b>
      {#if p.printing}<span class="live">Printing now</span>
      {:else if p.won && p.printed}<span>Printed {day(p.printed)}</span>
      {:else}<span>
          {listed(p.count ? contentsOf(p) : "Empty", p.printed ? "printed " + day(p.printed) : STATUSES[p.status])}
        </span>{/if}
      <!-- a spool that read empty made it through one of its prints -->
      {#if p.won}<small><Wand />Contains<br />magic filament</small>{/if}
    </span>
    {#if p.favorite}<Bookmark kind="cloth" />{/if}
  </span>
</button>
