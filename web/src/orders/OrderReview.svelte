<script lang="ts">
  // The list of what was read, to correct before it's added
  import { untrack } from "svelte";
  import PartArt from "../equipment/PartArt.svelte";
  import { KINDS } from "../equipment/parts";
  import { kindOf, lookOf } from "../filament/looks";
  import SpoolArt from "../filament/SpoolArt.svelte";
  import { post } from "../lib/api";
  import { dialog } from "../lib/dialog.svelte";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { grams, listed, plural } from "../lib/format";
  import { Saver } from "../lib/save.svelte";
  import { toast } from "../lib/toast.svelte";
  import { load, shop } from "../store.svelte";
  import { partLook, quantityFor, type Arrival, type Order, type OrderItem } from "./order";

  let { order, onback }: { order: Order; onback: () => void } = $props();
  const saver = new Saver();
  let arrival = $state<Arrival>("ordered");
  let saving = $state(false);
  let items = $state(untrack(() => order.items));

  /** As that filament looks on the shelf. */
  function drawn(item: OrderItem) {
    const filament = { ...item, brand: "Bambu Lab" };
    return { ...item, ...lookOf(filament, shop.data?.looks?.[kindOf(filament)], shop.catalog) };
  }

  const total = (of: typeof items) => of.reduce((n, i) => n + i.qty, 0);
  const parts = $derived(total(items.filter(i => i.part)));
  const spools = $derived(total(items) - parts);
  const counted = (spools: number, parts = 0) =>
    [spools && plural(spools, "spool"), parts && `${parts} ${parts === 1 ? "accessory" : "accessories"}`]
      .filter(Boolean)
      .join(" and ");

  function arrive(value: Arrival) {
    arrival = value;
    for (const item of items) item.qty = quantityFor(item, value);
  }
  async function add() {
    saving = true;
    await saver.run(async () => {
      const added = await post<{ added: number; parts: number; wishes: number }>("/api/order/add", {
        state: arrival,
        orders: order.numbers,
        date: order.date,
        items: items.filter(i => i.qty),
      });
      await load();
      dialog.close();
      if (added.parts && !added.added) shop.showTab("equipment");
      const granted = added.wishes && `${added.wishes} ${added.wishes === 1 ? "wish" : "wishes"} came true`;
      toast(listed(`${counted(spools, parts)} added`, granted));
    });
    saving = false;
  }
</script>

<div class="dh">
  <div>
    <!-- svelte-ignore a11y_autofocus -->
    <h2 id="dt" tabindex="-1" autofocus>Check the order</h2>
    <div class="muted num">{listed(order.numbers.length && "Order " + order.numbers.join(", "), order.date)}</div>
  </div>
</div>
<div class="imp">
  {#if order.onlyParts}
    <p class="muted">The spools from this order are already in your library, so only the accessories are selected.</p>
  {:else if order.before}
    <p class="warn">
      This order was already imported on {order.before.added} ({counted(order.before.spools, order.before.parts)}).
      Adding it again will count those twice.
    </p>
  {/if}
  <div class="seg2" role="radiogroup" aria-label="Status">
    <label>
      <input type="radio" name="arrival" checked={arrival === "ordered"} onchange={() => arrive("ordered")} />On the way
    </label>
    <label>
      <input type="radio" name="arrival" checked={arrival === "sealed"} onchange={() => arrive("sealed")} />Already here
    </label>
  </div>
  <div>
    {#each items as item}
      <div class={["oi", { zero: !item.qty }]}>
        {#if item.part}
          <PartArt part={partLook(item)} />
        {:else}
          <SpoolArt look={drawn(item)} full={1} />
        {/if}
        <div>
          {#if item.part}<b>{item.line}</b><small>{listed(item.color, KINDS[item.part])}</small>
          {:else}<b>{item.color}</b><small>
              {listed(item.line, grams(item.total ?? 0), item.refill && "refill")}
            </small>{/if}
          {#if item.have || item.coming}
            <small>
              {listed(
                item.have && item.have + (item.part ? " on your board" : " in your library"),
                item.coming && item.coming + " on the way",
                item.read !== item.qty && item.read + " in this order",
              )}
            </small>
          {/if}
          {#if item.check}<small class="warn">{item.check}</small>{/if}
        </div>
        <div class="step">
          <button
            aria-label="One fewer {item.color || item.line}"
            onclick={() => (item.qty = Math.max(0, item.qty - 1))}
          >
            −
          </button>
          <output>{item.qty}</output>
          <button
            aria-label="One more {item.color || item.line}"
            onclick={() => (item.qty = Math.min(99, item.qty + 1))}
          >
            +
          </button>
        </div>
      </div>
    {/each}
  </div>
  {#if order.unsure.length}
    <p class="muted">
      These lines look like filament but don't say which colors, so add them by hand: {#each order.unsure as line}<br
        />{line}{/each}
    </p>
  {/if}
  <ErrorLine {saver} />
  <div class="acts">
    <span class="sp"></span>
    <button class="btn quiet" onclick={onback}>Back</button>
    <button class="btn go" disabled={saving || !(spools + parts)} onclick={add}>
      Add {counted(spools, parts) || "nothing"}
    </button>
  </div>
</div>
