<script lang="ts">
  // Adding or changing a spool
  import { untrack } from "svelte";
  import { post } from "../lib/api";
  import { dialog } from "../lib/dialog.svelte";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { ago, grams, listed, plural, today } from "../lib/format";
  import { Saver } from "../lib/save.svelte";
  import { sums } from "../lib/sum-box";
  import { load, shop } from "../store.svelte";
  import type { CatalogColor, Spool } from "../types";
  import ColorList from "./ColorList.svelte";
  import ListField from "./ListField.svelte";
  import LookFields from "./LookFields.svelte";
  import { alike, catalogLook, kindOf, listed as bambusColor, lookFrom, lookOf, lookToSave, offers } from "./looks";
  import { brandChoices, isBambu, materialChoices, typeFromLine } from "./materials";
  import SpoolArt from "./SpoolArt.svelte";
  import SpoolCard from "./SpoolCard.svelte";
  import SpoolPast from "./SpoolPast.svelte";
  import { newSpool, spoolName, STATES, whyFull } from "./spools";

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
    opened: s.opened ?? "",
    dried: s.dried ?? "",
    state: s.state ?? "sealed",
    refill: s.refill ?? false,
  });
  /** The opened date from before On a spool opened it here. Set while that can still be taken back. */
  let openedHere = $state<{ opened: string } | null>(null);
  /** The opened date that setting it to Sealed here emptied. */
  let emptied = "";
  /** Only one that's unopened and in no slot can be a refill. The choice stays while it's what opened it. */
  const asksRefill = $derived(!old?.loaded && (draft.state === "sealed" || draft.state === "ordered" || !!openedHere));
  /** The colors the printer, Bambu or the order gave. A look is drawn over them and never replaces them. */
  let given = $state.raw(untrack(() => s.given?.hex ?? s.hex ?? []));
  let givenClear = untrack(() => !!(s.given?.clear ?? s.clear));
  /** As it's drawn. */
  let look = $state.raw(untrack(() => lookFrom(s)));
  /** The look was changed here, so it's saved for the filament. */
  let restyled = $state(false);
  /** The look goes back to the maker's when saved. */
  let resetting = $state(false);
  /** What the material is made of. Worked out from its name again once that changes. */
  let type = s.type ?? "";
  let onScale = $state<number | null>(null);
  let tare = $state(s.tare ?? null);
  let used = $state<number | null>(null);

  /** Set for a spool that hasn't been opened. Its Left is its Full spool, and what was typed comes back once it's Open. */
  const why = $derived(whyFull(draft.state));
  const left = $derived(why ? draft.total : draft.left);
  const filament = $derived({ brand: draft.brand, line: draft.line, color: draft.color, hex: given });
  /** Bambu's colors for the material, when it's one of theirs. */
  const bambuColors = $derived(
    isBambu(draft.brand) ? shop.catalog.filter(c => c.line.toLowerCase() === draft.line.trim().toLowerCase()) : [],
  );
  const known = $derived(isBambu(draft.brand) ? bambusColor(filament, shop.catalog) : undefined);
  const offer = $derived(offers({ ...filament, hex: look.hex }, shop.catalog));
  const saved = $derived(shop.data?.looks?.[kindOf(filament)]);
  /** A look was saved, or the spool has other colors than Bambu lists, as after an older printshop's one picker. */
  const resettable = $derived(!!old && !resetting && (!!saved || (!!known && known.hex.join() !== given.join())));
  const others = $derived(alike(shop.data?.spools ?? [], filament).filter(x => x.id !== old?.id).length);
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

  /** Draws it as the filament it now is, unless the look was being changed. */
  function relook() {
    if (restyled) return;
    resetting = false;
    look = lookFrom(lookOf({ ...filament, clear: givenClear }, saved, shop.catalog));
  }
  function pickColor(c: CatalogColor | null) {
    draft.color = c?.name ?? "";
    given = c?.hex ?? [];
    givenClear = !!c?.clear;
    restyled = false;
    if (c) relook();
    dialog.dirty = true;
  }
  /** Another brand or material. A listed one of Bambu's takes a color of that name, or else its first. */
  function refile() {
    type = "";
    dialog.dirty = true;
    if (bambuColors.length) pickColor(bambuColors.find(c => c.name === draft.color) ?? bambuColors[0]);
    else relook();
  }
  /** Putting a sealed refill on a spool opens it. Choosing Refill again takes that back. */
  function pickRefill(refill: boolean) {
    draft.refill = refill;
    if (!refill && old?.refill && draft.state === "sealed") {
      openedHere = { opened: draft.opened };
      draft.state = "open";
      draft.opened ||= today();
    } else if (refill && openedHere) {
      draft.state = "sealed";
      draft.opened = openedHere.opened;
      openedHere = null;
    }
  }
  /** A sealed spool has no opened date, so a mistake doesn't leave a wrong one behind. */
  function picked() {
    openedHere = null;
    if (draft.state === "sealed") {
      emptied = draft.opened;
      draft.opened = "";
    } else draft.opened ||= emptied;
  }
  function restyle() {
    restyled = true;
    resetting = false;
    dialog.dirty = true;
  }
  function reset() {
    if (known) [given, givenClear] = [known.hex, !!known.clear];
    restyled = false;
    resetting = true;
    look = lookFrom(lookOf({ ...filament, clear: givenClear }, undefined, shop.catalog));
    dialog.dirty = true;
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
      if (now.state !== before.state) {
        draft.state = now.state;
        openedHere = null;
      }
      old = now;
      onScale = used = null;
    }, message);

  function save(e: SubmitEvent) {
    e.preventDefault();
    const fields = Object.fromEntries(new FormData(e.currentTarget as HTMLFormElement));
    // A disabled field isn't in the form, so the weight is added here. Sending it counts as weighing the spool, so
    // leave it out when it's the same.
    if (old && left === old.left) delete fields.left;
    else fields.left = String(left ?? "");
    run(
      "/api/spool",
      {
        ...fields,
        brand: draft.brand.trim(),
        line: draft.line.trim(),
        color: draft.color.trim(),
        // Only a listed color of Bambu's gives the spools theirs back
        ...(resetting && !known
          ? { reset: true }
          : {
              // One without colors goes by the ones it's given now, or every such spool would look alike
              hex: given.length ? given : look.hex,
              clear: givenClear,
              ...(resetting && { reset: true }),
              ...(restyled && { look: lookToSave(look, offer, draft.line) }),
            }),
        type: type || typeFromLine(draft.line),
        refill: draft.refill,
        ...(old && { id: old.id }),
      },
      old ? "Saved" : "Spool added",
    );
  }
  function weigh(e: SubmitEvent) {
    e.preventDefault();
    if (weighed == null || badWeight) return;
    const now = Math.round(weighed * 10) / 10;
    // Less than a full spool on the scale means it has been opened
    const opened = now < old!.total && whyFull(old!.state) && { state: "open", opened: old!.opened || today() };
    quick("/api/spool", { left: now, tare, ...opened }, grams(weighed) + " left");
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
    <SpoolArt look={{ ...look, line: draft.line }} full={(left || 0) / (draft.total || 1000)} />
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
      <label>
        On the scale (g)<input type="number" {@attach sums} min="1" step="any" required bind:value={onScale} />
      </label>
      <label>Empty spool (g)<input type="number" {@attach sums} min="0" step="any" required bind:value={tare} /></label>
      <button class="btn" disabled={badWeight}>Update</button>
      <span class={["hint", { bad: badWeight }]} aria-live="polite">{weighHint}</span>
    </form>
    <form onsubmit={subtract}>
      <label>Used some (g)<input type="number" {@attach sums} min="0.1" step="any" required bind:value={used} /></label>
      <button class="btn">Subtract</button>
      <button type="button" class="btn dry" onclick={markDried}>Mark dried today</button>
    </form>
  </div>
{/if}

<form id="ed" onsubmit={save}>
  <ListField
    label="Brand"
    bind:value={draft.brand}
    options={brandChoices(shop.data?.spools ?? [])}
    other="Other…"
    placeholder="Who makes it?"
    onchange={refile}
  />
  <ListField
    label="Material"
    bind:value={draft.line}
    options={materialChoices(draft.brand, shop.catalog)}
    other={isBambu(draft.brand) ? "Not listed" : "Other…"}
    placeholder="PETG Basic"
    required
    onchange={refile}
  />
  {#if bambuColors.length}
    <ColorList
      colors={bambuColors}
      value={draft.color}
      onpick={pickColor}
      lookFor={c => catalogLook(c, shop.data?.looks, shop.catalog)}
      shown={{ ...look, line: draft.line }}
    />
  {/if}
  {#if !bambuColors.some(c => c.name === draft.color)}
    <label class="full">
      Color name<input
        maxlength="60"
        value={draft.color}
        oninput={e => {
          draft.color = e.currentTarget.value;
          relook();
        }}
      />
    </label>
  {/if}
  <LookFields bind:look {offer} line={draft.line} onchange={restyle} />
  {#if ((restyled || resetting) && others) || resettable}
    <div class="full aside">
      <span aria-live="polite">
        {#if (restyled || resetting) && others}Saving also changes your {plural(others, "other spool")} of this filament.{/if}
      </span>
      {#if resettable}<button type="button" onclick={reset}>
          {isBambu(draft.brand) && known ? "Reset to Bambu’s" : "Reset the look"}
        </button>{/if}
    </div>
  {/if}
  <hr />
  <label title={why || undefined}>
    Left (g)<input
      name="left"
      type="number"
      {@attach sums}
      min="0"
      step="any"
      disabled={!!why}
      aria-describedby={why ? "whyfull" : undefined}
      bind:value={() => left, v => (draft.left = v!)}
    />
  </label>
  <label>
    Full spool (g)<input name="total" type="number" {@attach sums} min="1" step="any" bind:value={draft.total} />
  </label>
  <!-- a touch screen has no tooltips, so it gets the reason in words -->
  {#if why}<span id="whyfull" class="full whyfull">{why}</span>{/if}
  {#if asksRefill}
    <fieldset class="full sf" aria-label="Spool or refill">
      <div class="seg2">
        {#each [[false, "On a spool"], [true, "Refill"]] as const as [value, name] (name)}<label>
            <input
              type="radio"
              name="refilled"
              checked={draft.refill === value}
              onchange={() => pickRefill(value)}
            />{name}
          </label>{/each}
      </div>
    </fieldset>
  {/if}
  <label>
    Status<select name="state" bind:value={draft.state} onchange={picked}>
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
  <label>Price ($)<input name="price" type="number" {@attach sums} min="0" step="0.01" value={s.price ?? ""} /></label>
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
