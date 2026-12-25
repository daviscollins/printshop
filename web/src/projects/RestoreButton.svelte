<script lang="ts">
  // Brings back an earlier save, or a file that was removed. It never replaces a file that's there.
  import type { Snippet } from "svelte";
  import { GUEST } from "../lib/browser";
  import type { Saver } from "../lib/save.svelte";
  import { toast } from "../lib/toast.svelte";
  import { change } from "./changes";

  let { sha, path, saver, children }: { sha: string; path: string; saver: Saver; children: Snippet } = $props();

  async function restore() {
    const added = await saver.run(() => change<{ name: string }>("/api/project/restore", { sha, path }));
    if (added) toast("Added " + added.name);
  }
</script>

{#if !GUEST}<button class="linkish lnk" onclick={restore}>{@render children()}</button>{/if}
