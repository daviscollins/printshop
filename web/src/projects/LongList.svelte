<script lang="ts">
  // Every project in one long list, for when the carts are too many
  import { day } from "../lib/format";
  import LockIcon from "../lib/LockIcon.svelte";
  import type { Project } from "../types";
  import Bookmark from "./Bookmark.svelte";
  import FilePicture from "./FilePicture.svelte";
  import { nameOf, placeOf } from "./groups";
  import { openProject } from "./open.svelte";
  import { modelsOf, STATUSES } from "./projects";

  let { projects }: { projects: Project[] } = $props();
  const open = (e: MouseEvent & { currentTarget: HTMLElement }, id: string) =>
    openProject(id, { from: e.currentTarget.closest(".row")?.querySelector<HTMLElement>(".mat") });
</script>

<div class="rows plist">
  {#each projects as p (p.id)}
    <div class="row">
      <FilePicture file={modelsOf(p).find(f => f.sha === p.cover)} photo={p.photo} />
      <div>
        <button class="nm" onclick={e => open(e, p.id)}>{nameOf(p.id)}</button>{#if p.secret}<LockIcon />{/if}
        {#if placeOf(p.id)}<small>{placeOf(p.id)}</small>{/if}
      </div>
      {#if p.favorite}<Bookmark kind="filled" label />{/if}
      <span class={["state", { live: p.printing }]}>{p.printing ? "Printing now" : STATUSES[p.status]}</span>
      <span class="last num">{p.printed ? day(p.printed) : ""}</span>
    </div>
  {/each}
</div>
