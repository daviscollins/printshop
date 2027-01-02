<script lang="ts">
  // A project or a group in a group's card: its picture, with its name under it
  import { fileUrl, thumbUrl } from "../lib/api";
  import { GUEST } from "../lib/browser";
  import { dropZone } from "../lib/drop";
  import { day, listed, plural } from "../lib/format";
  import LockIcon from "../lib/LockIcon.svelte";
  import type { Project } from "../types";
  import Bookmark from "./Bookmark.svelte";
  import { addFiles } from "./changes";
  import { nameOf, type Item } from "./groups";
  import { openGroup, openProject } from "./open.svelte";
  import { contentsOf, shotUrl, STATUSES } from "./projects";

  let { item }: { item: Item } = $props();
  const p = $derived(item.project);
  const inside = $derived(item.group?.projects ?? []);
  const printing = $derived(p ? p.printing : inside.some(p => p.printing));
  let picture: HTMLElement;

  const open = () =>
    p ? openProject(p.id, { from: picture.querySelector("img"), over: true }) : openGroup(item.id, { over: true });
  const drop = dropZone(files => GUEST || !p || addFiles(p.id, files));
</script>

{#snippet look(p: Project)}
  {#if p.photo}<img class="full" src={shotUrl(p.photo)} alt="" loading="lazy" decoding="async" />
  {:else if p.cover}<img src={thumbUrl(p.cover)} alt="" loading="lazy" decoding="async" />
  {:else if p.picture}<img class="full" src={fileUrl(p.picture)} alt="" loading="lazy" decoding="async" />{/if}
{/snippet}

<button class="tile" data-p={item.id} onclick={open} {@attach drop}>
  <span class="tpic" bind:this={picture}>
    {#if p}{@render look(p)}
    {:else}
      <span class="tmix">
        {#each inside.slice(0, 4) as its (its.id)}<span>{@render look(its)}</span>{/each}
      </span>
    {/if}
  </span>
  <span class="called">
    <b>{nameOf(item.id)}</b>{#if p?.secret}<LockIcon />{/if}{#if p?.favorite}<Bookmark kind="filled" label />{/if}
  </span>
  {#if printing}<small class="live">Printing now</small>
  {:else if p}<small>
      {p.printed ? "Printed " + day(p.printed) : listed(p.count ? contentsOf(p) : "Empty", STATUSES[p.status])}
    </small>
  {:else}<small>{plural(inside.length, "project")}</small>{/if}
</button>
