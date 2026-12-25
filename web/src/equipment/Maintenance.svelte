<script lang="ts">
  // The hour meter and the maintenance clipboard
  import { dialog } from "../lib/dialog.svelte";
  import { day, plural } from "../lib/format";
  import type { Care, CareTask, Printer } from "../types";
  import { byUrgency, careStats, dueOf, lateOf, odometer, readings } from "./care";
  import CareCard from "./CareCard.svelte";

  let { care, printer }: { care: Care; printer: Printer } = $props();
</script>

{#snippet list(tasks: CareTask[])}
  <ul>
    {#each byUrgency(tasks) as t (t.id)}
      <li>
        <button class={lateOf(t)} onclick={() => dialog.open(CareCard, { task: t, since: care.since })}>
          <i aria-hidden="true"></i><span>{t.name}</span><b>{dueOf(t)}</b>
        </button>
      </li>
    {/each}
  </ul>
{/snippet}

<div class="svc">
  <div class="mtr">
    <div class="odo" role="img" aria-label="{care.hours} hours printed">
      {#each odometer(care.hours) as d}<span class={{ t: d.tenth, z: d.zero }}>{d.digit}</span>{/each}
    </div>
    <h3>Hours printed</h3>
    <dl>
      {#each careStats(care) as s (s.label)}<div>
          <dt>{s.label}</dt>
          <dd>{s.value}</dd>
        </div>{/each}
    </dl>
    <div class="tmp">
      {#each readings(printer) as [name, value] (name)}<span>{name} <b>{value}</b></span>{/each}
    </div>
    <p>
      {care.since
        ? `Counting since ${day(care.since)}${care.account ? "" : ", from printshop's own log"}`
        : "Counts from the next print"}
    </p>
  </div>
  <div class="clip">
    <h3>Maintenance</h3>
    {#if care.codes.length}<p class="hms">
        The printer has {plural(care.codes.length, "notice")}. Check its screen.
      </p>{/if}
    <h4>Bambu's schedule</h4>
    {@render list(care.tasks.filter(t => t.must))}
    <h4>Suggested</h4>
    {@render list(care.tasks.filter(t => !t.must))}
  </div>
</div>
