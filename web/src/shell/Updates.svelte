<script lang="ts">
  // What's new since the installed version, and how to get it
  import { dialog } from "../lib/dialog.svelte";
  import { dayOf } from "../lib/format";
  import { readNotes, type Words } from "../lib/notes";
  import { toast } from "../lib/toast.svelte";
  import { commandLine } from "../lib/updates";
  import { shop } from "../store.svelte";
  import type { UpdatesView } from "../types";

  let { view }: { view: UpdatesView } = $props();
  const [newest] = $derived(view.releases);
  const version = $derived(shop.data?.update?.version);
  const line = $derived(commandLine(view.commands));
  let shown = $state<HTMLElement>();

  async function copy() {
    try {
      await navigator.clipboard.writeText(line);
      toast("Copied");
    } catch {
      if (shown) getSelection()?.selectAllChildren(shown);
      toast("Press Copy to finish");
    }
  }
</script>

{#snippet written(words: Words[])}
  {#each words as { text, bold, code, href }, i (i)}
    {#if href}<a {href} target="_blank" rel="noreferrer">{text}</a>
    {:else if code}<code>{text}</code>
    {:else if bold}<b>{text}</b>
    {:else}{text}{/if}
  {/each}
{/snippet}

<div class="dh">
  <div>
    <!-- svelte-ignore a11y_autofocus -->
    <h2 id="dt" tabindex="-1" autofocus>{newest ? "Update available" : "Up to date"}</h2>
    <div class="muted">
      {#if newest}printshop {newest.version} is out. You have {version}.{:else}You have the newest printshop.{/if}
    </div>
  </div>
</div>
<div class="imp">
  {#each view.releases as release (release.version)}
    <section class="rel">
      <h3>What's new in {release.version}<small>{dayOf(release.date)}</small></h3>
      {#each readNotes(release.notes) as block, i (i)}
        {#if block.kind === "heading"}<h4>{@render written(block.words)}</h4>
        {:else if block.kind === "text"}<p>{@render written(block.words)}</p>
        {:else if block.kind === "code"}<pre>{block.text}</pre>
        {:else}
          <svelte:element this={block.ordered ? "ol" : "ul"}>
            {#each block.items as item, n (n)}<li>{@render written(item)}</li>{/each}
          </svelte:element>
        {/if}
      {:else}<p>This release came without notes.</p>{/each}
    </section>
  {/each}
  {#if newest}
    <div class="how">
      {#if view.install === "not-a-release"}
        <h3>To update</h3>
        <p>This copy of printshop isn't exactly a release, so update it the way you got it.</p>
      {:else}
        <h3>To update</h3>
        <p>
          {#if newest.big}This is a big one that needs something from you, so read the notes first.{/if}
          Run this in a terminal on the computer that runs printshop:
        </p>
        <pre bind:this={shown}>{line}</pre>
      {/if}
    </div>
  {/if}
  <div class="acts">
    {#if newest && line}<button class="btn go" onclick={copy}>Copy command</button>{/if}
    <span class="sp"></span><button class="btn quiet" onclick={dialog.close}>Close</button>
  </div>
</div>
