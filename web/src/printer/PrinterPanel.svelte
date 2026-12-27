<script lang="ts">
  // What the printer and its AMS units show at the top of the page
  import { GUEST } from "../lib/browser";
  import { openPrintingProject } from "../projects/open.svelte";
  import { livePrint, printing } from "../projects/projects";
  import { openSetup } from "../setup/open";
  import type { Printer, Spool } from "../types";
  import Ams from "./Ams.svelte";
  import AmsLite from "./AmsLite.svelte";
  import Caliper from "./Caliper.svelte";
  import LivePrint from "./LivePrint.svelte";
  import Tube from "./Tube.svelte";
  import { progressOf } from "./progress";

  const CAMERA = { pitch: 0.72, yaw: -0.5, fov: 0.36, pad: 0.86 };

  let { printer, spools }: { printer: Printer; spools: Spool[] } = $props();
  const online = $derived(printer.status === "online");
  const units = $derived(printer.units ?? []);
  // An AMS and an AMS HT are drawn a little smaller, so the print still fits beside them
  const pair = $derived(units.length === 2 && units.filter(u => u.slots.length < 2).length === 1);
  const job = $derived(online ? printer.job : null);
  const live = $derived(livePrint());
  let gaugeWidth = $state(0);
</script>

{#if printer.status === "off"}
  <div class="note">
    <b>Connect the printer to see what's in the AMS.</b>{#if !GUEST}<br />Setup can also import your filament library
      from Bambu.<br /><button class="btn go" onclick={openSetup}>Set up printer</button>{/if}
  </div>
{:else}
  {#if !online}
    <div class="note">
      <b>{printer.status === "connecting" ? "Connecting to the printer" : "Printer not connected"}</b><br
      />{printer.error}{units.length ? " These are the last spools it reported." : ""}
    </div>
  {/if}
  <div class={["bench", { pair }]}>
    {#if job}<Tube {units} />{/if}
    {#each units as unit (unit.id)}
      {#if unit.model === "AMS lite"}<AmsLite {unit} {spools} />{:else}<Ams {unit} {spools} />{/if}
    {/each}
    {#if online && !units.length}<div class="note">Connected. Waiting for the AMS to report.</div>{/if}
    {#if online}
      <section class="gauge" aria-label="Print progress" bind:clientWidth={gaugeWidth}>
        {#if job}
          <div class="tapew">
            <div class="tape">
              <b>
                {#each (job.name || "Printing").split("_") as word, i}{#if i}_<wbr />{/if}{word}{/each}
              </b>
              <span class="num">{progressOf(job)}</span>{#if printing()}<button onclick={openPrintingProject}>
                  Open project
                </button>{/if}
            </div>
          </div>
        {/if}
        <Caliper percent={job ? Math.max(0, Math.min(100, job.pct || 0)) : null} />
        {#if live && gaugeWidth >= 100}{#key live.sha}<LivePrint
              file={live}
              className="live3"
              camera={CAMERA}
            />{/key}{/if}
      </section>
    {/if}
  </div>
{/if}
