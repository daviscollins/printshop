<script lang="ts">
  // Asks about a spool that reads empty. The printer's figure is an estimate, so only the owner can say.
  import { post } from "../lib/api";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { grams } from "../lib/format";
  import { Saver } from "../lib/save.svelte";
  import { sums } from "../lib/sum-box";
  import { load } from "../store.svelte";
  import type { Spool } from "../types";
  import { readsEmpty } from "./moods";
  import { spoolName } from "./spools";

  let { spools }: { spools: Spool[] } = $props();
  const saver = new Saver();
  /** The one that was just finished, and how many more of it there are. */
  let finished = $state.raw<{ spool: Spool; more: number; coming: number } | null>(null);
  let weighing = $state(false);
  let left = $state<number | null>(null);

  const asked = $derived(spools.find(readsEmpty));
  const spool = $derived(finished?.spool ?? asked);
  const name = $derived(spool && (spool.line === spoolName(spool) ? spool.line : `${spool.line} ${spoolName(spool)}`));
  const stock = $derived.by(() => {
    if (!finished) return "";
    const { more, coming } = finished;
    const way = coming === 1 ? "1 is on the way" : `${coming} are on the way`;
    if (more) return `You have ${more} more${coming ? `, and ${way}` : ""}.`;
    return coming ? `That was your last one, but ${way}.` : "That was your last one, and none is on the way.";
  });

  // Another spool's turn starts with the question. Every refresh brings a new copy of the same spool, so it goes by
  // the id alone, or what's being typed would be cleared every few seconds.
  const askedId = $derived(asked?.id);
  $effect(() => {
    void askedId;
    weighing = false;
    left = null;
  });

  const finish = (s: Spool) =>
    saver.run(async () => {
      const counts = await post<{ more: number; coming: number }>("/api/spool/finish", { id: s.id });
      finished = { spool: s, ...counts };
      await load();
    });
  const undo = (s: Spool) =>
    saver.run(async () => {
      await post("/api/spool/reopen", { id: s.id });
      await load();
      finished = null;
    });
  function keep(e: SubmitEvent, s: Spool) {
    e.preventDefault();
    if (!left) return;
    saver.run(
      async () => {
        await post("/api/spool", { id: s.id, left });
        await load();
      },
      grams(left) + " left",
    );
  }
</script>

{#if spool}
  <div class="bnr finish" role="group" aria-label="Empty spool">
    <div class="say" aria-live="polite">
      {#if finished}<b>{name} is finished.</b>{stock}
      {:else if weighing}<b>How much is left on {name}?</b>Weigh it, or take a guess.
      {:else}<b>{name} reads empty.</b>Is this roll finished?{/if}
      <ErrorLine {saver} />
    </div>
    {#if finished}
      <button class="btn" onclick={() => undo(spool)}>Undo</button>
      {#if /^https?:\/\//.test(spool.link)}<a class="btn" href={spool.link} target="_blank" rel="noreferrer noopener">
          Buy again
        </a>{/if}
      <button class="btn go" onclick={() => (finished = null)}>OK</button>
    {:else if weighing}
      <form onsubmit={e => keep(e, spool)}>
        <label>
          Left (g) <input
            type="number"
            {@attach sums}
            min="1"
            max={spool.total}
            step="any"
            required
            bind:value={left}
          />
        </label>
        <button type="button" class="btn" onclick={() => (weighing = false)}>Back</button>
        <button class="btn go">Keep it</button>
      </form>
    {:else}
      <button class="btn" onclick={() => (weighing = true)}>Some left</button>
      <button class="btn go" onclick={() => finish(spool)}>Finished</button>
    {/if}
  </div>
{/if}
