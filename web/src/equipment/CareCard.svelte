<script lang="ts">
  // One maintenance job: what to do, when it's due, and a button to log it
  import { post } from "../lib/api";
  import { GUEST } from "../lib/browser";
  import { dialog } from "../lib/dialog.svelte";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { day, plural, today } from "../lib/format";
  import { Saver } from "../lib/save.svelte";
  import { load, shop } from "../store.svelte";
  import type { CareTask } from "../types";
  import { dueOf, spanOf } from "./care";

  let { task: t, since }: { task: CareTask; since: number | null } = $props();
  const now = today();
  const saver = new Saver();
  // The printer the card was opened for, and its model
  const { desk: printer, model } = shop.data!;
  let date = $state(now);

  const due = $derived(
    t.says
      ? "The printer is asking for this"
      : t.left == null
        ? "Due when the printer asks for it"
        : t.left > 0
          ? "Due " + dueOf(t)
          : t.unit === "days" && t.left < 0
            ? `Due ${spanOf(-t.left)} ago`
            : "Due now",
  );

  const send = (body: { date: string } | { undo: true }, message: string) =>
    saver.run(async () => {
      await post("/api/care", { printer, task: t.id, ...body });
      await load();
      dialog.close();
    }, message);
</script>

<div class="dh">
  <div>
    <!-- svelte-ignore a11y_autofocus -->
    <h2 id="dt" tabindex="-1" autofocus>{t.name}</h2>
    <div class="muted">{due}</div>
  </div>
</div>
<div class="imp">
  <p style="margin:0">{t.how}</p>
  <dl class="facts" style="padding:0">
    <dt>How often</dt>
    <dd>
      {t.unit === "asked" ? "When the printer asks" : `Every ${t.every}`}{t.must && model
        ? `. Bambu's schedule for the ${model}`
        : ""}
    </dd>
    <dt>Last done</dt>
    <dd>
      {t.last
        ? day(t.last)
        : t.unit === "asked" || t.all
          ? "Not logged yet"
          : `Not logged yet, so it's counted from ${t.must && since ? "your first print, " : ""}${day(t.from)}`}
    </dd>
    {#if t.unit === "prints" || t.unit === "hours"}<dt>{t.all ? "In total" : "Since then"}</dt>
      <dd>{plural(t.count ?? 0, t.unit === "prints" ? "print" : "hour")}</dd>{/if}
    {#if t.have.length}<dt>You have</dt>
      <dd>{t.have.join(", ")}</dd>{/if}
  </dl>
  <ErrorLine {saver} />
  {#if !GUEST}
    <label class="muted">
      When you did it<input type="date" bind:value={date} max={now} style="display:block;margin-top:5px" />
    </label>
  {/if}
  <div class="acts">
    {#if t.last && !GUEST}<button class="btn quiet" onclick={() => send({ undo: true }, "Undone")}>
        Undo last
      </button>{/if}
    <span class="sp"></span>
    <button class="btn quiet" onclick={dialog.close}>Close</button>
    {#if !GUEST}<button class="btn go" onclick={() => send({ date }, "Marked as done")}>Mark as done</button>{/if}
  </div>
</div>
