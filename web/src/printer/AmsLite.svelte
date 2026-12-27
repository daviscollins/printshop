<script lang="ts">
  // An AMS lite from the front, with what's on each spool beside it on its own side
  import { fullness } from "../filament/spools";
  import type { AmsUnit, Spool } from "../types";
  import LiteStand from "./LiteStand.svelte";
  import SlotLabel from "./SlotLabel.svelte";

  let { unit, spools }: { unit: AmsUnit; spools: Spool[] } = $props();
  const slots = $derived(
    unit.slots.map(slot => ({ slot, spool: slot.spool ? spools.find(s => s.id === slot.spool) : undefined })),
  );
  const onStand = $derived(
    [1, 2, 3, 4].map(n => {
      const found = slots.find(s => s.slot.n === n);
      if (found?.slot.loaded) return { ...(found.spool ?? found.slot), full: found.spool ? fullness(found.spool) : 1 };
      return found && !found.slot.loaded && found.slot.present ? { full: 1 } : null;
    }),
  );
  // The back spool's label goes above the front one's
  const SIDES = [
    { side: "l", numbers: [2, 1] },
    { side: "r", numbers: [4, 3] },
  ];
</script>

<section class="lite">
  <div class="rig">
    <div class="art">
      <LiteStand spools={onStand} />
      <h2>{unit.name}</h2>
    </div>
    {#each SIDES as { side, numbers } (side)}
      <div class="side {side}">
        {#each numbers as n (n)}
          {const found = $derived(slots.find(s => s.slot.n === n))}
          <div>
            {#if found}<SlotLabel slot={found.slot} spool={found.spool} />{/if}
          </div>
        {/each}
      </div>
    {/each}
  </div>
</section>
