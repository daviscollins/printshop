<script lang="ts">
  // What the printer and its AMS units show on the minimal desk: the print, and a line for each slot
  import { NO_COLOR } from "../filament/paint";
  import { isHex } from "../lib/color";
  import { openPrintingProject } from "../projects/open.svelte";
  import { livePrint, printing } from "../projects/projects";
  import type { AmsUnit, Printer, Slot, Spool } from "../types";
  import { airOf, columnsOf, feedsOf, sharedColumns } from "./bays";
  import LivePrint from "./LivePrint.svelte";
  import MinimalSlot from "./MinimalSlot.svelte";
  import PrinterNotes from "./PrinterNotes.svelte";
  import { progressOf } from "./progress";
  import { toolPrinting } from "./tools";

  const CAMERA = { pitch: 0.5, yaw: -0.5, fov: 0.36, pad: 0.92 };

  let { printer, spools }: { printer: Printer; spools: Spool[] } = $props();
  const online = $derived(printer.status === "online");
  const units = $derived(printer.units ?? []);
  const job = $derived(online ? printer.job : null);
  const percent = $derived(Math.round(Math.max(0, Math.min(100, job?.pct || 0))));
  const live = $derived(livePrint());

  /** The color being printed: what's in the slot in use, or what the tool gets from outside. */
  const color = $derived.by(() => {
    const slot = units.flatMap(u => u.slots).find(s => s.loaded && s.feeding);
    const outside = printer.tools?.find(t => t.printing)?.outside;
    return ((slot?.loaded && slot.hex) || outside?.hex)?.find(isHex) ?? NO_COLOR;
  });

  const spoolOf = (slot: Slot) => (slot.spool ? spools.find(s => s.id === slot.spool) : undefined);
  const toolOf = (unit: AmsUnit, slot: Slot) => (unit.built_in ? printer.tools?.find(t => t.n === slot.n) : undefined);
</script>

<PrinterNotes {printer} />
{#if printer.status !== "off" && (online || units.length)}
  <div class={["mtr", "mcard", { idle: !online }]}>
    {#if online}
      <section class="mjob" aria-label="Print progress">
        {#if job}
          <div class="mhead">
            {#if live}{#key live.key}<LivePrint file={live.file} className="mlive" camera={CAMERA} />{/key}{/if}
            <div>
              {#if printing()}<button class="mname" onclick={openPrintingProject}>{job.name || "Printing"}</button>
              {:else}<b class="mname">{job.name || "Printing"}</b>{/if}
              <span class="num">{progressOf(job)}</span>
            </div>
          </div>
          <div class="mbar" role="progressbar" aria-valuenow={percent} aria-label="Print progress">
            <i style:width="{percent}%" style:background={color}></i>
          </div>
          <div class="mfoot num">
            <b>{percent}%</b><span>{printer.tools ? toolPrinting(printer.tools) : ""}</span>
          </div>
        {:else}<b class="mname">Nothing is printing</b>{/if}
      </section>
    {/if}
    <div class="munits" style:--all={sharedColumns(units)}>
      {#each units as unit (unit.id)}
        <section style:--c={columnsOf(unit)}>
          <h2>
            {unit.name}{#if feedsOf(unit)}<span>{feedsOf(unit)}</span>{/if}
            {#each airOf(unit) as air (air)}<span class="num">{air}</span>{/each}
          </h2>
          <div class="mslots">
            {#each unit.slots as slot (slot.id)}
              <MinimalSlot {slot} spool={spoolOf(slot)} tool={toolOf(unit, slot)} alone={unit.slots.length < 2} />
            {/each}
          </div>
        </section>
      {:else}<p>Connected. Waiting for the AMS to report.</p>{/each}
    </div>
  </div>
{/if}
