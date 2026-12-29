<script lang="ts">
  // Which printer's desk is in front, and how each of them is doing. Only there with several printers.
  import { tick } from "svelte";
  import { statusOf } from "../lib/desks";
  import { shop } from "../store.svelte";
  import { goTo, moving } from "./moving.svelte";

  const printers = $derived(shop.data?.printers ?? []);
  const at = $derived(moving.to ?? shop.data?.desk);
  const place = $derived(
    Math.max(
      0,
      printers.findIndex(p => p.id === at),
    ),
  );
  // Worked out again with every refresh, which is often enough for "Finished" to go
  const states = $derived(printers.map(p => statusOf(p, Date.now() / 1000)));
  let tray = $state<HTMLElement>();
  let row = $state<HTMLElement>();

  function onkeydown(e: KeyboardEvent) {
    const by = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (!by) return;
    const next = (place + by + printers.length) % printers.length;
    (row!.children[next] as HTMLElement).focus({ preventScroll: true });
    pick(printers[next].id);
  }

  /** Between a desk and a minimal one there's a new tray, which gets the focus the old one had. */
  async function pick(printer: string) {
    const old = row;
    await goTo(printer);
    await tick();
    if (!old?.isConnected)
      document.querySelector<HTMLElement>(".desktray [aria-selected=true]")?.focus({ preventScroll: true });
  }

  // With more than fit, the one in front is kept in view
  $effect(() => {
    const button = row?.children[place] as HTMLElement | undefined;
    if (!button || !tray) return;
    const { offsetLeft: left, offsetWidth: width } = button;
    if (left < tray.scrollLeft) tray.scrollLeft = left;
    else if (left + width > tray.scrollLeft + tray.clientWidth - 6)
      tray.scrollLeft = left + width - tray.clientWidth + 6;
  });
</script>

{#if printers.length > 1}
  <div class="desktrayroom">
    <div class="desktray" bind:this={tray}>
      <div
        class="desks"
        role="tablist"
        aria-label="Printer"
        tabindex="-1"
        style:--n={printers.length}
        style:--at={place}
        bind:this={row}
        {onkeydown}
      >
        {#each printers as p, i (p.id)}
          <button
            role="tab"
            aria-controls="printer"
            aria-selected={i === place}
            aria-label="{p.name}, {states[i].full}"
            tabindex={i === place ? 0 : -1}
            onclick={() => pick(p.id)}
          >
            <b>{p.name}</b><small>{states[i].short}</small>
          </button>
        {/each}
      </div>
    </div>
  </div>
{/if}
