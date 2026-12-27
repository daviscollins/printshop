<script lang="ts">
  // Adding or changing a spool
  import { untrack } from "svelte";
  import { post } from "../lib/api";
  import { dialog } from "../lib/dialog.svelte";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { ago, grams, listed, today } from "../lib/format";
  import { isHex } from "../lib/color";
  import { Saver } from "../lib/save.svelte";
  import { load, shop } from "../store.svelte";
  import type { CatalogColor, Spool } from "../types";
  import { isBambu, typeFromLine } from "./materials";
  import { NO_COLOR, swatch } from "./paint";
  import SpoolArt from "./SpoolArt.svelte";
  import SpoolCard from "./SpoolCard.svelte";
  import SpoolPast from "./SpoolPast.svelte";
  import { newSpool, spoolName, STATES } from "./spools";

  let { spool, from }: { spool?: Spool; from?: Partial<Spool> } = $props();

  // A copy from the moment it was opened, so a refresh in the background can't change what's being typed
  let old = $state.raw(untrack(() => spool));
  const s: Partial<Spool> = untrack(() => old ?? from ?? newSpool());
  const saver = new Saver();

  let draft = $state({
    brand: s.brand ?? "",
    line: s.line ?? "",
    color: s.color ?? "",
    left: s.left ?? 0,
    total: s.total ?? 1000,
    hex: s.hex ?? [],
    clear: !!s.clear,
    opened: s.opened ?? "",
    dried: s.dried ?? "",
    state: s.state ?? "sealed",
  });
  /** What the material is made of. Worked out from its name again once that changes. */
  let type = s.type ?? "";
  let onScale = $state<number | null>(null);
  let tare = $state(s.tare ?? null);
  let used = $state<number | null>(null);

  const bambuColors = $derived(
    isBambu(draft.brand) ? shop.catalog.filter(c => c.line.toLowerCase() === draft.line.trim().toLowerCase()) : [],
  );
  const weighed = $derived(onScale && tare != null ? onScale - tare : null);
  const badWeight = $derived(weighed != null && (weighed < 0 || weighed > s.total!));
  const weighHint = $derived(
    weighed == null
      ? "The empty spool weight is remembered for next time."
      : weighed < 0
        ? "That's less than the empty spool."
        : badWeight
          ? "That's more than a full spool, so check the empty spool weight."
          : grams(weighed) + " of filament left",
  );

  function pickColor(c: CatalogColor) {
    draft.color = c.name;
    draft.hex = c.hex;
    draft.clear = !!c.clear;
    dialog.dirty = true;
  }
  function mixColor(hex: string) {
    draft.hex = [hex.toUpperCase()];
    draft.clear = false;
  }
  /** Saves, and closes the card if it worked. */
  const run = (path: string, body: object, message: string) =>
    saver.run(async () => {
      await post(path, body);
      await load();
      dialog.close();
    }, message);

  /** The buttons at the top. They save at once, but leave the card open if there's something typed below. */
  const quick = (path: string, body: object, message: string) =>
    saver.run(async () => {
      const before = old!;
      await post(path, { id: before.id, ...body });
      await load();
      const now = shop.data?.spools.find(x => x.id === before.id);
      if (!dialog.dirty || !now) return dialog.close();
      if (now.left !== before.left) draft.left = now.left;
      if (now.opened !== before.opened) draft.opened = now.opened;
      if (now.dried !== before.dried) draft.dried = now.dried;
      if (now.state !== before.state) draft.state = now.state;
      old = now;
      onScale = used = null;
    }, message);

  function save(e: SubmitEvent) {
    e.preventDefault();
    const fields = Object.fromEntries(new FormData(e.currentTarget as HTMLFormElement));
    // Sending the weight counts as weighing it, so leave it out when it's the same
    if (old && draft.left === old.left) delete fields.left;
    run(
      "/api/spool",
      {
        ...fields,
        hex: draft.hex,
        clear: draft.clear,
        type: type || typeFromLine(draft.line),
        ...(old && { id: old.id }),
      },
      old ? "Saved" : "Spool added",
    );
  }
  function weigh(e: SubmitEvent) {
    e.preventDefault();
    if (weighed == null || badWeight) return;
    quick("/api/spool", { left: Math.round(weighed * 10) / 10, tare }, grams(weighed) + " left");
  }
  function subtract(e: SubmitEvent) {
    e.preventDefault();
    quick("/api/use", { grams: used }, "Subtracted " + grams(used ?? 0));
  }
  function markDried() {
    quick("/api/spool", { dried: today() }, "Marked dried today");
  }
  function remove() {
    dialog.confirm("Delete this spool?", "Delete", () => run("/api/delete", { id: old!.id }, "Spool deleted"));
  }
  const finish = () => run("/api/spool/finish", { id: old!.id }, "Marked finished");
  const reopen = () => run("/api/spool/reopen", { id: old!.id }, "Back on the shelf");
  const another = () =>
    dialog.mayClose() &&
    dialog.open(SpoolCard, {
      from: { ...s, left: s.total, state: "sealed", opened: "", dried: "", note: "", place: "", tagged: false },
    });
</script>

<div class="dh">
  <span id="pv" style="line-height:0">
    <SpoolArt
      look={{ hex: draft.hex, clear: draft.clear, line: draft.line }}
      full={(draft.left || 0) / (draft.total || 1000)}
    />
  </span>
  <div>
    <!-- svelte-ignore a11y_autofocus -->
    <h2 id="dt" tabindex="-1" autofocus>{old ? spoolName(old) : "Add spool"}</h2>
    {#if old}
      <div class="muted num">{listed(old.line, `${grams(old.left)} of ${grams(old.total)}`, old.loaded)}</div>
      <div class="muted" style="font-size:13.5px">
        {[
          old.tagged && "Bambu tag",
          old.in_bambu && "In your Bambu library",
          old.dried && "Dried " + ago(old.dried),
          old.finished && "Finished " + ago(old.finished),
        ]
          .filter(Boolean)
          .join(". ")}
      </div>
    {:else}
      <div class="muted">{listed(draft.line, draft.color) || "Enter a material to see Bambu's colors for it"}</div>
    {/if}
  </div>
</div>

{#if old}<SpoolPast spool={old} />{/if}
<!-- there's nothing left to weigh on a finished one -->
{#if old && old.state !== "finished"}
  <div class="quick">
    <form onsubmit={weigh}>
      <label>On the scale (g)<input type="number" min="1" step="any" required bind:value={onScale} /></label>
      <label>Empty spool (g)<input type="number" min="0" step="any" required bind:value={tare} /></label>
      <button class="btn" disabled={badWeight}>Update</button>
      <span class={["hint", { bad: badWeight }]} aria-live="polite">{weighHint}</span>
    </form>
    <form onsubmit={subtract}>
      <label>Used some (g)<input type="number" min="0.1" step="any" required bind:value={used} /></label>
      <button class="btn">Subtract</button>
      <button type="button" class="btn dry" onclick={markDried}>Mark dried today</button>
    </form>
  </div>
{/if}

<form id="ed" onsubmit={save}>
  <label>Brand<input name="brand" list="brands" bind:value={draft.brand} /></label>
  <label>
    Material<input
      name="line"
      list="lines"
      required
      placeholder="PETG Basic"
      bind:value={draft.line}
      oninput={() => (type = "")}
    />
  </label>
  {#if bambuColors.length}
    <div class="full">
      <div class="sw">
        {#each bambuColors as c (c.sku + c.name)}
          <button
            type="button"
            title={c.name}
            aria-label={c.name}
            aria-pressed={c.name === draft.color}
            style:background={swatch(c.hex)}
            onclick={() => pickColor(c)}
          ></button>
        {/each}
      </div>
    </div>
  {/if}
  <label>Color name<input name="color" bind:value={draft.color} /></label>
  <label>
    Color<input
      type="color"
      value={isHex(draft.hex[0] ?? "") ? draft.hex[0] : NO_COLOR}
      oninput={e => mixColor(e.currentTarget.value)}
    />
  </label>
  <hr />
  <label>Left (g)<input name="left" type="number" min="0" step="any" bind:value={draft.left} /></label>
  <label>Full spool (g)<input name="total" type="number" min="1" step="any" bind:value={draft.total} /></label>
  <label>
    Status<select name="state" bind:value={draft.state}>
      {#each Object.entries(STATES) as [value, name] (value)}<option {value}>{name}</option>{/each}
    </select>
  </label>
  <label>Where it's kept<input name="place" list="places" placeholder="Rack, bin 1" value={s.place ?? ""} /></label>
  <label>
    Opened<input name="opened" type="date" class={{ unset: !draft.opened }} bind:value={draft.opened} />
  </label>
  <label>
    Last dried<input name="dried" type="date" class={{ unset: !draft.dried }} bind:value={draft.dried} />
  </label>
  <hr />
  <label>Price ($)<input name="price" type="number" min="0" step="0.01" value={s.price ?? ""} /></label>
  <label>Link to buy again<input name="link" type="url" placeholder="https://" value={s.link ?? ""} /></label>
  <label class="full">Notes<textarea name="note" value={s.note ?? ""}></textarea></label>
  {#if /^https?:\/\//.test(s.link ?? "")}<a
      class="full"
      style="color:var(--teal)"
      href={s.link}
      target="_blank"
      rel="noreferrer noopener"
    >
      Buy again
    </a>{/if}
  <ErrorLine {saver} />
  <div class="acts stay">
    {#if old}
      <button type="button" class="btn quiet danger" onclick={remove}>Delete</button>
      <button type="button" class="btn quiet" onclick={another}>Add another like this</button>
      {#if old.state === "finished"}<button type="button" class="btn quiet" onclick={reopen}>Reopen</button>
      {:else if old.state !== "ordered"}<button type="button" class="btn quiet" onclick={finish}>
          Mark finished
        </button>{/if}
    {/if}
    <span class="sp"></span>
    <button type="button" class="btn quiet" onclick={dialog.close}>Cancel</button>
    <button class="btn go">{old ? "Save" : "Add spool"}</button>
  </div>
</form>
