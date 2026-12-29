<script lang="ts">
  // An AMS lite from the front, with what's on each spool beside it on its own side
  import Aura from "../filament/Aura.svelte";
  import { moodOf } from "../filament/moods";
  import { fullness } from "../filament/spools";
  import { shop } from "../store.svelte";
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
  // In LiteStand's drawing, which is 380 wide: where its tubes run down behind it, and its spools
  const PORTS = [137, 159, 221, 243];
  const SPOOLS = [
    { x: 126, y: 100, r: 60 },
    { x: 98, y: 208, r: 72 },
    { x: 282, y: 208, r: 72 },
    { x: 254, y: 100, r: 60 },
  ];
  const lit = $derived(slots.find(s => s.spool && moodOf(s.spool, shop.data?.settings.edge_g ?? 0) === "super"));
  const onArt = (n: number) => (art: HTMLElement) => {
    const { x, y, r } = SPOOLS[n - 1];
    const size = art.offsetWidth / 380;
    return { x: x * size, y: y * size, width: r * 2 * size, height: r * 2 * size, corner: r * size };
  };
  // The back spool's label goes above the front one's
  const SIDES = [
    { side: "l", numbers: [1, 2] },
    { side: "r", numbers: [4, 3] },
  ];
</script>

<section class="lite">
  <div class="rig">
    <div class="art">
      {#if lit}<Aura place={onArt(lit.slot.n)} reach={46} />{/if}
      {#each slots as { slot } (slot.id)}<i class="port" data-port={slot.id} style:left="{PORTS[slot.n - 1] / 3.8}%"
        ></i>{/each}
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
