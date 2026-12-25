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
  import { drawers, openProject } from "./open.svelte";
  import { shotUrl, STATUSES } from "./projects";
  import Ribbon from "./Ribbon.svelte";

  let { project: p }: { project: Project } = $props();
  let button: HTMLElement;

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
    {#if p.cover}<img src={thumbUrl(p.cover)} alt="" />{:else if p.picture && !p.photo}<img
        src={fileUrl(p.picture)}
        alt=""
      />{/if}
  </span>
  <span class="ft">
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
    </span>
  </span>
  {#if p.favorite}<Ribbon />{/if}
</button>
