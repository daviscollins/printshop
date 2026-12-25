<script lang="ts">
  // The printer and its AMS units, standing on a desk
  import { GUEST } from "../lib/browser";
  import { dialog } from "../lib/dialog.svelte";
  import type { Part, State } from "../types";
  import AmsArt from "./AmsArt.svelte";
  import { airText, jobText, arrange } from "./setup";
  import Maintenance from "./Maintenance.svelte";
  import PartEditor from "./PartEditor.svelte";
  import { partState } from "./parts";
  import PlantArt from "./PlantArt.svelte";
  import PrinterArt from "./PrinterArt.svelte";

  let { data }: { data: State } = $props();
  const online = $derived(data.printer.status === "online");
  const job = $derived(online ? data.printer.job : null);
  const setup = $derived(arrange(data.parts, data.printer));
  const connected = $derived(online ? "Connected" : "Not connected");
  // The hour meter hangs on the wall above the desk whenever there's room beside what's standing on it,
  // moving things closer together if that's what it takes. With only a printer and its AMS, a wide screen has
  // room for the clipboard too: maintenance.css does that.
  let gear = $state<HTMLElement>();
  let room = $state("");
  const solo = $derived(!setup.rest.length && !setup.others.length);

  /** The width the desk needs: its padding, what stands on it and the spaces between, then the meter. */
  const needed = (widths: number[], padding: number, between: number, meter: number) =>
    padding + widths.reduce((sum, w) => sum + w, 0) + between * (widths.length - 1) + meter;

  $effect(() => {
    const el = gear;
    void setup; // what's on the desk may have changed
    if (!el) return;
    const measure = () => {
      const width = el.clientWidth;
      if (!data.care || (solo && width >= 840)) return void (room = "");
      const stands = [...el.querySelectorAll<HTMLElement>(".stand:not(.pl)")];
      // measured as they are when spread out, whichever way they're standing now
      const compact = el.classList.contains("compact");
      el.classList.remove("compact");
      const spread = needed(
        stands.map(s => s.offsetWidth),
        40,
        34,
        268,
      );
      el.classList.toggle("compact", compact);
      const close = needed(
        stands.map(s => Math.max(150, ...[...s.querySelectorAll<HTMLElement>(".eq")].map(eq => eq.offsetWidth))),
        24,
        20,
        232,
      );
      if (width >= spread + 34 + 74) room = "meter withplant";
      else if (width >= spread) room = "meter";
      else room = width >= close ? "meter compact" : "";
    };
    const observer = new ResizeObserver(measure);
    for (const watched of [el, ...el.querySelectorAll(".stand:not(.pl)")]) observer.observe(watched);
    return () => observer.disconnect();
  });

  const gone = (p: Part) => p.state === "ordered" || !p.qty;

  const edit = (p: Part) => dialog.open(PartEditor, { id: p.id });
  const addPrinter = () => dialog.open(PartEditor, { fresh: { kind: "gear", name: "Bambu Lab P2S", on: true } });
</script>

{#snippet label(name: string, sub: string, onclick: () => void, disabled = false)}
  <button class="lb" {onclick} {disabled}><b>{name}</b><small>{sub}</small></button>
{/snippet}

{#if !setup.empty}
  <section class={["gear", solo && "solo", room]} bind:this={gear} aria-label="Printer and AMS">
    <div class="scn">
      <div class="stand prnt">
        <div class="stack">
          {#if setup.top}<div class="eq ab"><AmsArt unit={setup.top.unit} /></div>{/if}
          <div class="eq prn"><PrinterArt {job} on={online} /></div>
        </div>
        <div class="tags">
          {#if setup.main}
            {const main = $derived(setup.main)}
            {@render label(main.name, jobText(job, online), () => edit(main))}
          {:else}
            {@render label("P2S", jobText(job, online), addPrinter, GUEST)}
          {/if}
          {#if setup.top}
            {const top = $derived(setup.top)}
            {@render label(top.part.name, airText(top.unit) || connected, () => edit(top.part))}
          {/if}
        </div>
      </div>
      {#each setup.rest as x (x.key)}
        <div class={["stand", gone(x.part) && "gn"]}>
          <div class="eq {x.ht ? 'ah' : 'ab'}"><AmsArt unit={x.unit} ht={x.ht} /></div>
          <div class="tags">
            {@render label(
              x.part.name,
              airText(x.unit) || partState(x.part) || (online ? "Not reporting" : "Not connected"),
              () => edit(x.part),
            )}
          </div>
        </div>
      {/each}
      {#each setup.others as p (p.id)}
        <div class={["stand", gone(p) && "gn"]}>
          <div class="eq prn sm"><PrinterArt /></div>
          <div class="tags">{@render label(p.name, partState(p) || "Set up", () => edit(p))}</div>
        </div>
      {/each}
      <div class="stand pl">
        <PlantArt />
        <div class="tags"></div>
      </div>
    </div>
    {#if data.care}<Maintenance care={data.care} printer={data.printer} />{/if}
  </section>
{/if}
