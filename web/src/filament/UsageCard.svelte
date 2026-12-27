<script lang="ts">
  // What the counter opens: the filament that was used. The months stand on a stage as spools on end, wound with the
  // colors that were printed, and beside them is what it went on, with a length of each.
  import type { Attachment } from "svelte/attachments";
  import { brightness, isHex } from "../lib/color";
  import { dialog } from "../lib/dialog.svelte";
  import { day, grams, kilograms, listed, plural } from "../lib/format";
  import { money } from "../projects/cost";
  import { shop } from "../store.svelte";
  import Odometer from "./Odometer.svelte";
  import { fill, GROUPS, monthName, monthOf, months, rowsBy, sumOf, type Group, type Sum } from "./usage";
  import { used } from "./used.svelte";

  let group = $state<Group>("color");
  /** The month that's pressed. */
  let picked = $state("");

  const lines = $derived(used.usage?.lines ?? []);
  const wins = $derived(used.usage?.wins.length ?? 0);
  const costs = $derived(!!shop.data?.settings.cost);
  const all = $derived(sumOf(lines));
  const prints = $derived(new Set(lines.map(line => line.print).filter(Boolean)).size);
  const spools = $derived(months(lines));
  const month = $derived(spools.find(m => m.id === picked));
  const rows = $derived(rowsBy(group, month ? lines.filter(line => monthOf(line.at) === month.id) : lines));
  const most = $derived(Math.max(1, ...spools.map(m => m.grams)));
  const longest = $derived(Math.max(1, ...rows.map(row => row.grams)));

  const inWords = (sum: Sum) => sum.bands.map(band => `${band.name} ${grams(band.grams)}`).join(", ");
  const priced = (sum: Sum) =>
    costs && listed(sum.cost > 0 && money(sum.cost), sum.unpriced >= 1 && `${grams(sum.unpriced)} without a price`);
  const isDark = (hex: string[]) => !!hex[0] && isHex(hex[0]) && brightness(hex[0]) < 60;

  /** The latest month is at the end, so that's where it starts. */
  const fromTheEnd: Attachment<HTMLElement> = el => {
    el.scrollLeft = el.scrollWidth;
  };
</script>

<div class="dh ph" id="ucover">
  <span class="mtr"><Odometer value={all.grams} /></span>
  <div>
    <!-- svelte-ignore a11y_autofocus -->
    <h2 id="dt" tabindex="-1" autofocus>Filament used</h2>
    <div class="muted">
      {#if lines.length}
        {listed(
          `${plural(prints, "print")} since ${day(used.usage!.since!)}`,
          priced(all),
          wins && `${plural(wins, "filament chicken")} won`,
        )}
      {:else}Nothing yet{/if}
    </div>
  </div>
  <div class="phb"><button class="btn quiet" onclick={dialog.close}>Close</button></div>
</div>

{#if lines.length}
  <div class="pg usage">
    <div class="pl">
      <div class="chips" role="group" aria-label="Show by">
        {#each Object.entries(GROUPS) as [id, name] (id)}
          <button class="chip" aria-pressed={group === id} onclick={() => (group = id as Group)}>{name}</button>
        {/each}
      </div>
      <ul>
        {#each rows as row, i (i)}
          <li>
            <b>{row.name}</b><span class="num">{grams(row.grams)}</span>
            <span class="rod" style:--w={row.grams / longest} title={row.bands.length > 1 ? inWords(row) : undefined}>
              {#each row.bands as band, n (n)}<i style:--f={fill(band.hex)} style:--g={band.grams}></i>{/each}
            </span>
            <small>{row.about}</small><small class="num">{costs && row.cost > 0 ? money(row.cost) : ""}</small>
          </li>
        {/each}
      </ul>
    </div>
    <div class="pr">
      <div class="vw show">
        <p>
          <b>{month ? monthName(month.id, true) : "Month by month"}</b>
          {month ? listed(grams(month.grams), priced(month)) : "Press a month to see what it went on"}
        </p>
        <div class="sill" {@attach fromTheEnd}>
          {#each spools as m (m.id)}
            <button
              class={["month", { dim: month && month !== m }]}
              aria-pressed={month === m}
              title={inWords(m)}
              onclick={() => (picked = month === m ? "" : m.id)}
            >
              <span class="stand">
                {#if m.bands.length}
                  <span class="coil">
                    <!-- the unknown at the bottom, then most used first -->
                    {#each m.bands.toSorted((a, b) => Number(!b.hex.length) - Number(!a.hex.length)) as band, i (i)}<i
                        class={["band", { dk: isDark(band.hex) }]}
                        style:--f={fill(band.hex)}
                        style:--part={band.grams / most}
                      ></i>{/each}
                  </span>
                {/if}
              </span>
              <span class="lb"><b>{monthName(m.id)}</b><small>{kilograms(m.grams)}</small></span>
              <span class="sr">{inWords(m)}</span>
            </button>
          {/each}
        </div>
      </div>
    </div>
  </div>
{:else}
  <p class="nothing">What you print shows up here: how much filament each month, and what it went on.</p>
{/if}
