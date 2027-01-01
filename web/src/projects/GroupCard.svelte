<script lang="ts">
  // What's in a group. It's only a folder, so there's nothing to fill in.
  import { untrack } from "svelte";
  import { GUEST } from "../lib/browser";
  import CloseButton from "../lib/CloseButton.svelte";
  import { dialog } from "../lib/dialog.svelte";
  import { plural } from "../lib/format";
  import { shop } from "../store.svelte";
  import Cart from "./Cart.svelte";
  import { itemsIn, nameOf } from "./groups";
  import NewProject from "./NewProject.svelte";
  import type { Kept } from "./open.svelte";
  import Place from "./Place.svelte";
  import { inOrder } from "./search";

  let { id, kept }: { id: string; kept: Kept } = $props();
  const inside = $derived(inOrder((shop.projects?.projects ?? []).filter(p => p.id.startsWith(id + "/"))));
  const items = $derived(itemsIn(inside, id));
  let at = $state(untrack(() => kept.at ?? 0));
  $effect(() => {
    kept.at = at;
  });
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
  <div class="where"><Place {id} /><span class="muted">{plural(inside.length, "project")}</span></div>
  <Cart {items} bind:at inCard />
  {#if !GUEST}
    <div class="acts">
      <span class="sp"></span><button
        class="btn"
        onclick={() => dialog.open(NewProject, { group: id }, { over: true })}
      >
        New project in {nameOf(id)}
      </button>
    </div>
  {/if}
</div>
