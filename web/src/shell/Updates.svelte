<script lang="ts">
  // What's new since the installed version, installing it, and how that's going
  import { untrack } from "svelte";
  import { post } from "../lib/api";
  import { dialog } from "../lib/dialog.svelte";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { dayOf } from "../lib/format";
  import { readNotes, type Words } from "../lib/notes";
  import { Saver } from "../lib/save.svelte";
  import { toast } from "../lib/toast.svelte";
  import { commandLine, isRunning, latest, stepAt, STEPS, whatWentWrong } from "../lib/updates";
  import { load, shop } from "../store.svelte";
  import type { UpdatesView } from "../types";

  let { view: first }: { view: UpdatesView } = $props();
  // svelte-ignore state_referenced_locally
  let view = $state.raw(first);
  const saver = new Saver();
  const [newest] = $derived(view.releases);
  const version = $derived(shop.data?.update?.version);
  const progress = $derived(shop.data?.update?.progress);
  const running = $derived(isRunning(progress));
  const at = $derived(progress ? stepAt(progress, shop.away) : 0);
  /** The id of the update asked for from this card. */
  let mine = $state("");
  /** About this release or the one just asked for, which may have been withdrawn since. Not one before them. */
  const failed = $derived(!!progress && (progress.to === newest?.version || progress.id === mine));
  const wrong = $derived(failed ? whatWentWrong(progress, view.app) : "");
  const line = $derived(commandLine(view.commands));
  let shown = $state<HTMLElement>();
  let asking = $state(false);

  // Follows it more closely than the rest of the page does
  $effect(() => {
    if (!running) return;
    let waiting = false;
    const timer = setInterval(async () => {
      if (waiting) return;
      waiting = true;
      await load();
      waiting = false;
    }, 1000);
    return () => {
      clearInterval(timer);
      latest(untrack(() => progress)).then(
        now => (view = now),
        () => {}, // the page is about to reload, or says that it lost the connection
      );
    };
  });

  function askToInstall() {
    const printing = shop.data?.printers.some(p => p.printer.job);
    dialog.ask(
      `Install printshop ${newest.version}? It's away for a moment while it restarts.` +
        (printing ? " Your print carries on, but printshop doesn't follow it until it's back." : ""),
      "Install",
      async () => {
        asking = true;
        await saver.run(async () => {
          mine = (await post<{ id: string }>("/api/updates/install", { version: newest.version })).id;
          await load();
          // It may have ended already, which changes what there is to install
          if (!running) view = await latest(progress);
        });
        asking = false;
      },
    );
  }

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
    <h2 id="dt" tabindex="-1" autofocus>
      {running ? "Installing update" : newest ? "Update available" : "Up to date"}
    </h2>
    {#if running || newest}
      <div class="muted">
        {#if running}You can close this. It carries on.{:else}From {version} to {newest!.version}{/if}
      </div>
    {/if}
  </div>
  {#if newest && !running && view.install === "yes"}
    <button class="btn go install" disabled={asking} onclick={askToInstall}>
      {asking ? "Starting" : wrong && progress?.to === newest.version ? "Try again" : "Install"}
    </button>
  {/if}
</div>
<div class="imp">
  {#if progress && running}
    <section class="rel" role="status">
      <h3>printshop {progress.to}</h3>
      <ol class="steps">
        {#each STEPS as { name }, i (name)}
          <li class={{ done: i < at }} aria-current={i === at ? "step" : undefined}>{name}</li>
        {/each}
      </ol>
      {#if progress.step === "going-back"}
        <p>That didn't work, so {progress.from || "the version before"} is being put back.</p>
      {:else if at === STEPS.length - 1 && !shop.longAway}<p>This page reloads when it's back.</p>{/if}
      {#if shop.longAway}<p>It's been 5 minutes. Check the computer that runs printshop.</p>{/if}
    </section>
  {:else if wrong}
    <section class="rel" role="status">
      <h3>printshop {progress!.to} wasn't installed</h3>
      <p>{wrong}</p>
    </section>
  {/if}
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
  {#if newest && !running && (view.install !== "yes" || wrong || saver.error)}
    <div class="how">
      {#if view.install === "not-a-release"}
        <h3>To update</h3>
        <p>
          This copy isn't an official release, so it can't be updated from here. Update it the way you installed it.
        </p>
      {:else if view.app}
        <h3>{view.install === "yes" ? "To update by hand" : "To update"}</h3>
        <p>
          {#if newest.big}This is a big one that needs something from you, so read the notes first.{/if}
          On the Mac that runs printshop,
          <a href={newest.url} target="_blank" rel="noreferrer">download {newest.version}</a>, drag it to Applications,
          and open it.
        </p>
      {:else}
        <h3>{view.install === "yes" ? "To update by hand" : "To update"}</h3>
        <p>
          {#if newest.big}This is a big one that needs something from you, so read the notes first.{/if}
          Run this in a terminal on the computer that runs printshop:
        </p>
        <pre bind:this={shown}>{line}</pre>
        {#if view.install === "off"}
          <p>To install from this page next time, run <code>UPDATES=1 ./setup.sh</code> in place of the last step.</p>
        {/if}
      {/if}
    </div>
  {/if}
  <ErrorLine {saver} />
  <div class="acts">
    {#if newest && !running && line && (view.install !== "yes" || wrong || saver.error)}
      <button class={["btn", view.install !== "yes" && "go"]} onclick={copy}>Copy command</button>
    {/if}
    <span class="sp"></span><button class="btn quiet" onclick={dialog.close}>Close</button>
  </div>
</div>
