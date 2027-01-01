<script lang="ts">
  // A group on the cart: up to three of its models behind one front, and a label with a brass edge
  import { thumbUrl } from "../lib/api";
  import { plural } from "../lib/format";
  import { canMorph } from "../lib/morph";
  import Glass from "./Glass.svelte";
  import { nameOf, type Group } from "./groups";
  import { drawers, openGroup } from "./open.svelte";
  import { lineUp } from "./line-up";

  let { group, inCard = false }: { group: Group; inCard?: boolean } = $props();
  let model = $state.raw<HTMLImageElement | null>(null);
  /** The models in one picture, which the front then bends like any other. */
  let picture = $state("");
  const covers = $derived(
    group.projects
      .flatMap(p => p.cover ?? [])
      .slice(0, 3)
      .join(),
  );
  const printing = $derived(group.projects.some(p => p.printing));

  $effect(() => {
    let isCurrent = true;
    lineUp(covers ? covers.split(",").map(thumbUrl) : []).then(made => isCurrent && (picture = made));
    return () => (isCurrent = false);
  });

  function open() {
    if (!canMorph()) return openGroup(group.id, { over: inCard });
    // The drawer slides open first
    drawers.add(group.id);
    setTimeout(() => openGroup(group.id, { over: inCard }), 170);
  }
</script>

<button class={["dw", "grp", { open: drawers.has(group.id) }]} data-p={group.id} onclick={open}>
  <span class="in">
    {#key picture}
      {#if picture}<img src={picture} alt="" onload={e => (model = e.currentTarget as HTMLImageElement)} />{/if}
    {/key}
  </span>
  <span class="ft">
    <Glass model={picture ? model : null} />
    <span class="card">
      <b><span>{nameOf(group.id)}</span></b>
      <span>
        {plural(group.projects.length, "project")}{#if printing}, <em class="live">printing now</em>{/if}
      </span>
    </span>
  </span>
</button>
