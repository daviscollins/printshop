<script lang="ts">
  // The spools of one material, side by side
  import { dayOf, grams, kilograms, listed, plural } from "../lib/format";
  import { prefs } from "../lib/prefs.svelte";
  import type { Spool } from "../types";
  import Aura from "./Aura.svelte";
  import BoxArt from "./BoxArt.svelte";
  import { moodOf } from "./moods";
  import { nervous } from "./nerves";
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
    /** Spools with this many grams or less are on the edge. */
    edge: number;
  }
  let { name, spools, left, stock, need, edge }: Props = $props();

  const boxed = (s: Spool) => (s.state === "sealed" || s.state === "ordered") && !s.loaded;
  const aroundSpool = (pic: HTMLElement) => {
    const { offsetLeft, offsetTop, offsetWidth: size } = pic.querySelector<HTMLElement>(".spool")!;
    return { x: offsetLeft + size / 2, y: offsetTop + size / 2, width: size, height: size, corner: size / 2 };
  };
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
      {const mood = $derived(moodOf(s, edge))}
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
        <span class={["pic", { super: mood === "super" }]} {@attach nervous(prefs.reduced ? "" : mood)}>
          {#if mood === "super"}<Aura place={aroundSpool} reach={46} />{/if}
          {#if boxed(s)}<BoxArt look={s} />{:else}<SpoolArt look={s} full={fullness(s)} />{/if}
          {#if prefs.reduced && (mood === "shaky" || mood === "scared")}
            <!-- in place of the shiver -->
            <svg class="shakes" viewBox="0 0 130 106" aria-hidden="true">
              <path d="M9 38q-5 15 0 30M4 43q-3.5 10 0 20M121 38q5 15 0 30M126 43q3.5 10 0 20" />
            </svg>
          {/if}
        </span><span class="board"></span>
        <span class="nm etch">{spoolName(s)}</span>
        <span class={["num etch", { low }]}>
          {s.state === "finished" ? listed("Finished", dayOf(s.finished)).replace(",", "") : grams(s.left)}{low
            ? ", low"
            : ""}
        </span>
        <span class="where etch">{whereabouts(s)}</span>
      </button>
    {/each}
  </div>
</section>
