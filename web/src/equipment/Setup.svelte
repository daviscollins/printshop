<script lang="ts">
  // The printer and its AMS units, standing on a desk
  import { GUEST } from "../lib/browser";
  import { dialog } from "../lib/dialog.svelte";
  import { modelOf, printerNamed } from "../lib/models";
  import { openSetup } from "../setup/open";
  import type { Part, State } from "../types";
  import AmsArt from "./AmsArt.svelte";
  import { airText, arrange, besideOf, fittedTools, jobText, wallFrom, type AmsOnDesk } from "./setup";
  import { airOf } from "../printer/bays";
  import Maintenance from "./Maintenance.svelte";
  import PartEditor from "./PartEditor.svelte";
  import { partState } from "./parts";
  import CatPicture from "./CatPicture.svelte";
  import { decorOf } from "./decor";
  import OrnamentArt from "./OrnamentArt.svelte";
  import PrinterArt from "./PrinterArt.svelte";

  /** `parts` are the ones that fit this printer. */
  let { data, parts }: { data: State; parts: Part[] } = $props();
  const online = $derived(data.printer.status === "online");
  const job = $derived(online ? data.printer.job : null);
  const setup = $derived(arrange(parts, data.printer, data.model));
  const decor = $derived(decorOf(data.printers.findIndex(p => p.id === data.desk)));
  /** The readings of the printer's own AMS. */
  const air = $derived(setup.own && online ? airOf(setup.own) : []);
  const size = (x: AmsOnDesk) => (x.lite ? "al" : x.ht ? "ah" : "ab");
  const connected = $derived(online ? "Connected" : "Not connected");
  // The hour meter and the clipboard hang on the wall above the desk when there's room beside what's standing
  // on it. The clipboard is the first to go below, then the meter, after moving things closer together.
  let gear = $state<HTMLElement>();
  let room = $state("");
  const wall = $derived(room === "above");
  const beside = $derived(besideOf(setup));
  /** Whether its label shares the row under the printer: an AMS HT is too narrow to have one under it. */
  const shares = (x: AmsOnDesk) => wall && x.ht;

  /** The width the desk needs: its padding, what stands on it and the spaces between, then the meter. */
  const needed = (widths: number[], padding: number, between: number, meter: number) =>
    padding + widths.reduce((sum, w) => sum + w, 0) + between * (widths.length - 1) + meter;

  $effect(() => {
    const el = gear;
    void setup; // what's on the desk may have changed
    if (!el) return;
    const measure = () => {
      const width = el.clientWidth;
      if (!data.care) return void (room = "");
      if (width >= wallFrom(setup)) return void (room = "above");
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
    measure();
    const observer = new ResizeObserver(measure);
    for (const watched of [el, ...el.querySelectorAll(".stand:not(.pl)")]) observer.observe(watched);
    return () => observer.disconnect();
  });

  const gone = (p: Part) => p.state === "ordered" || !p.qty;
  const kept = $derived(setup.stored.printers.length + setup.stored.ams.length);

  const edit = (p: Part) => dialog.open(PartEditor, { id: p.id });
  const model = $derived(modelOf(data.model));
  const addPrinter = () =>
    model
      ? dialog.open(PartEditor, { fresh: { kind: "gear", name: `Bambu Lab ${model.name}`, on: true } })
      : openSetup();
</script>

{#snippet label(name: string, sub: string, onclick: () => void, disabled = false, air: string[] = [])}
  <button class="lb" {onclick} {disabled}>
    <b>{name}</b><small>{sub}</small>{#each air as line}<small class="air">{line}</small>{/each}
  </button>
{/snippet}

{#snippet amsLabel(x: AmsOnDesk)}
  {@render label(
    x.part.name,
    airText(x.unit) || partState(x.part) || (x.unit ? connected : online ? "Not reporting" : "Not connected"),
    () => edit(x.part),
  )}
{/snippet}

{#if !setup.empty}
  <section class={["gear", room, wall && beside]} bind:this={gear} aria-label="Printer and AMS">
    <div class="scn">
      <div class="stand prnt">
        <div class="stack">
          {#if setup.top}<div class="eq ab"><AmsArt unit={setup.top.unit} /></div>{/if}
          <div class={["eq prn", data.model?.toLowerCase()]}>
            <PrinterArt
              {job}
              on={online}
              model={data.model}
              unit={setup.own}
              fitted={fittedTools(data.parts, data.printer)}
              out={data.printer.tools?.find(t => t.state === "head")?.n}
            />
          </div>
        </div>
        <div class="tags">
          {#if setup.main}
            {const main = $derived(setup.main)}
            {@render label(main.name, jobText(job, online), () => edit(main), false, air)}
          {:else}
            {@render label(model?.name ?? "Printer", jobText(job, online), addPrinter, GUEST, air)}
          {/if}
          {#if setup.top}
            {const top = $derived(setup.top)}
            {@render label(top.part.name, airText(top.unit) || connected, () => edit(top.part))}
          {/if}
          {#each setup.rest.filter(shares) as x (x.key)}{@render amsLabel(x)}{/each}
        </div>
      </div>
      {#each setup.rest as x (x.key)}
        <div class={["stand", gone(x.part) && "gn"]}>
          <div class={["eq", size(x)]}><AmsArt unit={x.unit} ht={x.ht} lite={x.lite} /></div>
          <div class="tags">
            {#if !shares(x)}{@render amsLabel(x)}{/if}
          </div>
        </div>
      {/each}
      <div class="stand pl">
        {#if decor.picture}<CatPicture cat={decor.picture} />{/if}
        {#if decor.ornament}<OrnamentArt kind={decor.ornament} />{/if}
        <div class="tags"></div>
      </div>
    </div>
    {#if data.care}<Maintenance care={data.care} printer={data.printer} model={data.model} />{/if}
  </section>
{/if}

{#if kept}
  <section class="store" aria-labelledby="stored">
    <h2 id="stored">In storage</h2>
    <div class="ledge">
      {#each setup.stored.printers as p (p.id)}
        <div class={["stand", gone(p) && "gn"]}>
          <div class={["eq prn", printerNamed(p.name)?.toLowerCase()]}>
            <PrinterArt model={printerNamed(p.name)} />
          </div>
          <div class="tags">{@render label(p.name, partState(p) || "In storage", () => edit(p))}</div>
        </div>
      {/each}
      {#each setup.stored.ams as x (x.key)}
        <div class={["stand", gone(x.part) && "gn"]}>
          <div class={["eq", size(x)]}><AmsArt unit={null} ht={x.ht} lite={x.lite} /></div>
          <div class="tags">{@render label(x.part.name, partState(x.part) || "In storage", () => edit(x.part))}</div>
        </div>
      {/each}
    </div>
  </section>
{/if}
