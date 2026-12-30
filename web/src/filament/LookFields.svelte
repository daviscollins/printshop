<script lang="ts">
  // How a filament looks, on its card: a square for each color, how they meet, its finish and its flecks
  import { tick } from "svelte";
  import { isHex } from "../lib/color";
  import type { Finish, SavedLook } from "../types";
  import type { Offers } from "./looks";
  import { finishOf, hasFiber, NO_COLOR } from "./paint";

  interface Props {
    look: SavedLook & { hex: string[] };
    offer: Offers;
    /** The material, which says what it starts out as. */
    line: string;
    onchange: () => void;
  }
  let { look = $bindable(), offer, line, onchange }: Props = $props();

  const FINISHES: [Finish, string][] = [
    ["regular", "Regular"],
    ["silk", "Silk"],
    ["matte", "Matte"],
    ["metallic", "Metallic"],
    ["glow", "Glow in the dark"],
  ];
  const finish = $derived(look.finish ?? finishOf(line));
  let box = $state<HTMLElement>();
  let dragged: { list: string; from: number } | null = null;

  function set(change: SavedLook) {
    look = { ...look, ...change };
    onchange();
  }
  async function move(list: "hex" | "glitter" | "specks", from: number, to: number) {
    const colors = [...(look[list] ?? [])];
    if (from === to || to < 0 || to >= colors.length) return;
    colors.splice(to, 0, ...colors.splice(from, 1));
    set({ [list]: colors });
    await tick();
    box?.querySelectorAll<HTMLElement>(`[data-list="${list}"]`)[to]?.focus();
  }
</script>

<!-- A row of color squares. `fewest` and `most` are the same where the number is the maker's. -->
{#snippet shades(list: "hex" | "glitter" | "specks", name: string, fewest: number, most: number)}
  <!-- a filament with no color yet still has a square to start from, and a button to add another -->
  {const colors = $derived(list === "hex" && !look.hex.length ? [NO_COLOR] : (look[list] ?? []))}
  <div class="lrow">
    <span>{name}</span>
    <div class="shades" role="group" aria-label={name}>
      {#each colors as color, i (i)}
        <span
          class="shade"
          role="presentation"
          draggable={colors.length > 1}
          ondragstart={() => (dragged = { list, from: i })}
          ondragover={e => dragged?.list === list && e.preventDefault()}
          ondrop={e => {
            e.preventDefault();
            if (dragged?.list === list) move(list, dragged.from, i);
            dragged = null;
          }}
          ondragend={() => (dragged = null)}
        >
          <input
            type="color"
            data-list={list}
            aria-label={colors.length > 1
              ? `${name} ${i + 1} of ${colors.length}. Arrow keys move it.`
              : list === "hex" && !look.hex.length
                ? "Color, not picked yet"
                : name}
            value={isHex(color) ? color : NO_COLOR}
            oninput={e => set({ [list]: colors.with(i, e.currentTarget.value.toUpperCase()) })}
            onkeydown={e => {
              const step = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
              if (!step) return;
              e.preventDefault();
              move(list, i, i + step);
            }}
          />
          {#if colors.length > fewest}
            <button
              type="button"
              class="unshade"
              aria-label="Remove {name.toLowerCase()} {i + 1}"
              onclick={() => set({ [list]: colors.toSpliced(i, 1) })}
            >
              ×
            </button>
          {/if}
        </span>
      {/each}
      {#if colors.length < most}
        <button
          type="button"
          class="add"
          aria-label="Add a {name.toLowerCase()} color"
          onclick={() => set({ [list]: [...colors, "#FFFFFF"] })}
        >
          +
        </button>
      {/if}
    </div>
  </div>
{/snippet}

<div class="full look" bind:this={box}>
  {@render shades(
    "hex",
    look.hex.length > 1 ? "Colors" : "Color",
    offer.count ? 1 : look.hex.length,
    offer.count ? 8 : look.hex.length,
  )}
  {#if offer.blend && look.hex.length === 2}
    <div class="lrow">
      <span>Blend</span>
      <div class="seg2" role="radiogroup" aria-label="Blend">
        {#each [[false, "Gradient"], [true, "Dual color"]] as const as [value, name] (name)}
          <label>
            <input type="radio" checked={!!look.split === value} onchange={() => set({ split: value })} />{name}
          </label>
        {/each}
      </div>
    </div>
  {/if}
  {#if offer.finish}
    <label class="lrow">
      <span>Finish</span>
      <select value={finish} onchange={e => set({ finish: e.currentTarget.value as Finish })}>
        {#each FINISHES as [value, name] (value)}<option {value}>{name}</option>{/each}
      </select>
    </label>
  {/if}
  {#if offer.glitter}{@render shades("glitter", "Glitter", 0, 4)}{/if}
  {#if offer.specks}{@render shades("specks", "Specks", 0, 4)}{/if}
  {#if finish === "metallic"}
    <div class="lrow">
      <span>Shimmer</span>
      <div class="shades">
        <input
          type="color"
          aria-label="Shimmer"
          value={look.shimmer ?? "#FFFFFF"}
          oninput={e => set({ shimmer: e.currentTarget.value.toUpperCase() })}
        />
      </div>
    </div>
  {/if}
  {#if offer.extras}
    <div class="lrow">
      <span>Also</span>
      <div class="ticks">
        <label>
          <input
            type="checkbox"
            checked={!!look.clear}
            onchange={e => set({ clear: e.currentTarget.checked })}
          />See-through
        </label>
        <label>
          <input
            type="checkbox"
            checked={look.fiber ?? hasFiber(line)}
            onchange={e => set({ fiber: e.currentTarget.checked })}
          />Fiber flecks
        </label>
      </div>
    </div>
  {/if}
</div>
