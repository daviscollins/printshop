<script lang="ts">
  // The groups that a project or group is in, from the top down. Each opens with a click.
  import { dialog } from "../lib/dialog.svelte";
  import { nameOf, wayTo } from "./groups";
  import { goTo } from "./open.svelte";

  let { id }: { id: string } = $props();
</script>

<nav class="place" aria-label="Where it is">
  <button onclick={dialog.closeAll}>3D Prints</button>
  {#each wayTo(id) as group (group)}<i aria-hidden="true">/</i><button onclick={() => goTo(group)}>
      {nameOf(group)}
    </button>{/each}
</nav>
