<script lang="ts">
  // The spools of one material, side by side
  import { grams, kilograms, listed, plural } from "../lib/format";
  import type { Spool } from "../types";
  import BoxArt from "./BoxArt.svelte";
  import { pickUp, shelf } from "./pick-up.svelte";
  import SpoolArt from "./SpoolArt.svelte";
  import { fullness, spoolName, type Stock } from "./spools";

  interface Props {
    name: string;
    spools: Spool[];
    left: number;
    stock: Stock;
    /** Grams the next print needs. Spools with less are dimmed. */
    need: number;
  }
  let { name, spools, left, stock, need }: Props = $props();

  const boxed = (s: Spool) => (s.state === "sealed" || s.state === "ordered") && !s.loaded;
  function whereabouts(s: Spool) {
    const state = s.state === "sealed" ? "Sealed" : s.state === "ordered" ? "On the way" : "";
    const coming = stock.isLow(s) && stock.coming(s);
    return listed(state, s.loaded || s.place, coming && coming + " on the way");
  }
</script>

<section class="shelf">
  <h2 class="etch">{name}<span class="num">{plural(spools.length, "spool")}, {kilograms(left)}</span></h2>
  <div class="rack">
    {#each spools as s (s.id)}
      {const low = $derived(stock.isLow(s))}
      <button
        class={[
          "item",
          {
            dim: need && s.left < need,
            way: s.state === "ordered",
            gone: s.id === shelf.lifted,
            land: s.id === shelf.landing,
          },
        ]}
        data-id={s.id}
        onclick={() => pickUp(s)}
      >
        <span class="pic">
          {#if boxed(s)}<BoxArt look={s} />{:else}<SpoolArt look={s} full={fullness(s)} />{/if}
        </span><span class="board"></span>
        <span class="nm etch">{spoolName(s)}</span>
        <span class={["num etch", { low }]}>
          {s.state === "finished" ? "Finished" : grams(s.left)}{low ? ", low" : ""}
        </span>
        <span class="where etch">{whereabouts(s)}</span>
      </button>
    {/each}
  </div>
</section>
