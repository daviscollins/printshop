<script lang="ts">
  // Which slot of the rack a tool goes in. One that's taken says what comes off.
  import type { Part } from "../types";
  import { slotsOf } from "./parts";

  let { parts, model, slot = $bindable() }: { parts: Part[]; model: string | undefined; slot: string } = $props();
  const slots = $derived(slotsOf(parts, model));
  const other = $derived(slots.find(s => String(s.n) === slot)?.part);
</script>

<fieldset class="full sf">
  <legend>Which slot does it go in?</legend>
  <div class="slots" style:--wide={slots.length} style:--narrow={Math.ceil(slots.length / 2)}>
    {#each slots as { n, part } (n)}
      {const holds = $derived(part ? (part.size ? `${part.size} mm` : "Taken") : "Empty")}
      <!-- not a label, which each form styles its own way -->
      <div class="cell">
        <input
          type="radio"
          name="position"
          value={String(n)}
          aria-label="Slot {n}, {holds.toLowerCase()}"
          required
          bind:group={slot}
        />
        <b class="num">{n}</b><small>{holds}</small>
      </div>
    {/each}
  </div>
  <p class="muted" aria-live="polite">
    {!slot
      ? "Pick the one it's in on the printer."
      : other
        ? `Tool ${slot} comes off the printer.`
        : `Slot ${slot} is empty.`}
  </p>
</fieldset>

<style>
  .slots {
    display: grid;
    grid-template-columns: repeat(var(--wide), minmax(0, 1fr));
    gap: 6px;
  }
  .cell {
    position: relative;
    display: grid;
    justify-items: center;
    gap: 1px;
    padding: 7px 0 8px;
    border: 1px solid #5a677a59;
    border-radius: 10px;
    background: linear-gradient(#ffffff, #e2e7ed);
    color: #1f2731;
    font-size: 15px;
    cursor: pointer;
  }
  .cell:has(:checked) {
    background: linear-gradient(#17606c, #23818f);
    border-color: #0d4650;
    box-shadow: inset 0 2px 5px #0007;
    color: #fff;
  }
  .cell:has(:focus-visible) {
    outline: 3px solid #23818f;
    outline-offset: 2px;
  }
  /* the whole square is what's pressed */
  .cell input {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    margin: 0;
    opacity: 0;
    cursor: pointer;
  }
  small {
    font-size: 12px;
    white-space: nowrap;
  }
  p {
    margin: 8px 0 0;
    font-size: 13.5px;
  }
  @media (max-width: 560px) {
    .slots {
      grid-template-columns: repeat(var(--narrow), minmax(0, 1fr));
    }
  }
</style>
