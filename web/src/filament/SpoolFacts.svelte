<script lang="ts">
  // A spool as a guest sees it
  import { dialog } from "../lib/dialog.svelte";
  import { ago, grams } from "../lib/format";
  import type { Spool } from "../types";
  import SpoolArt from "./SpoolArt.svelte";
  import SpoolPast from "./SpoolPast.svelte";
  import { maySeeUsage } from "./used.svelte";
  import { fullness, spoolName, STATES } from "./spools";

  let { spool: s }: { spool: Spool } = $props();
  const facts = $derived(
    [
      ["Material", [s.brand, s.line].filter(Boolean).join(" ")],
      ["Left", `${grams(s.left)} of ${grams(s.total)}`],
      ["Status", STATES[s.state]],
      ["Loaded in", s.loaded],
      ["Kept in", s.place],
      ["Last dried", s.dried && ago(s.dried)],
    ].filter(([, value]) => value),
  );
</script>

<div class="dh">
  <span id="pv" style="line-height:0"><SpoolArt look={s} full={fullness(s)} /></span>
  <!-- svelte-ignore a11y_autofocus -->
  <div><h2 id="dt" tabindex="-1" autofocus>{spoolName(s)}</h2></div>
  <button class="btn quiet" style="margin-left:auto" onclick={dialog.close}>Close</button>
</div>
{#if maySeeUsage()}<SpoolPast spool={s} />{/if}
<dl class="facts">
  {#each facts as [name, value] (name)}<dt>{name}</dt>
    <dd class="num">{value}</dd>{/each}
</dl>
