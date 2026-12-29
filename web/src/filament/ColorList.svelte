<script lang="ts">
  // Bambu's colors of one material: a button that shows the one picked, and opens them all with their names
  import type { CatalogColor, Look } from "../types";
  import { paint } from "./paint";

  interface Props {
    colors: CatalogColor[];
    /** The color's name. One that isn't listed, or "", shows as Not listed. */
    value: string;
    onpick: (color: CatalogColor | null) => void;
    /** How each one looks on the shelf. */
    lookFor: (color: CatalogColor) => Partial<Look>;
    /** How the picked one looks on the card, with what isn't saved yet. */
    shown: Partial<Look> & { line: string };
  }
  let { colors, value, onpick, lookFor, shown }: Props = $props();

  const picked = $derived(colors.find(c => c.name.toLowerCase() === value.trim().toLowerCase()));
  let open = $state(false);
  let button = $state<HTMLButtonElement>();
  const id = $props.id();

  function close() {
    open = false;
    button?.focus();
  }
  /**
   * A click closes the list, which takes the radio with it before it can say that it changed, so the pick is made here.
   * The arrow keys click too, with no `detail`, and leave the list open.
   */
  function clicked(e: MouseEvent, color: CatalogColor | null) {
    if (!e.detail) return;
    if (color ? color !== picked : picked) onpick(color);
    close();
  }
  function keys(e: KeyboardEvent) {
    if (e.key !== "Escape" && e.key !== "Enter") return;
    // Escape closes this list, not the card
    e.preventDefault();
    e.stopPropagation();
    close();
  }
</script>

{#snippet choice(color: CatalogColor | null)}
  <label>
    <input
      type="radio"
      name={id}
      checked={color ? color === picked : !picked}
      onchange={() => onpick(color)}
      onclick={e => clicked(e, color)}
      onkeydown={keys}
    />
    <i class={{ unknown: !color }} style:background={color && paint(lookFor(color)).css}></i>
    <span>{color?.name ?? "Not listed"}</span>
  </label>
{/snippet}

<div class="full colors">
  <span id="{id}-label">Color</span>
  <button
    type="button"
    class="picked"
    bind:this={button}
    aria-expanded={open}
    aria-labelledby="{id}-label {id}-name"
    onclick={() => (open = !open)}
  >
    <i class={{ unknown: !picked }} style:background={picked && paint(shown).css}></i>
    <span id="{id}-name">{picked?.name ?? "Not listed"}</span>
  </button>
  {#if open}
    <div class="choices" role="radiogroup" aria-labelledby="{id}-label">
      {#each colors as color (color.sku + color.name)}{@render choice(color)}{/each}
      {@render choice(null)}
    </div>
  {/if}
</div>
