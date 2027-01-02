<script lang="ts">
  // Adding a spool: whose it is, which one, then how it is now. Bambu's are picked from the catalog.
  // Other brands, and Bambu colors that aren't in it, are described by hand.
  import { tick } from "svelte";
  import { post } from "../lib/api";
  import { dialog } from "../lib/dialog.svelte";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { listed, plural } from "../lib/format";
  import { Saver } from "../lib/save.svelte";
  import { sums } from "../lib/sum-box";
  import { load, shop } from "../store.svelte";
  import type { CatalogColor, SpoolState } from "../types";
  import ListField from "./ListField.svelte";
  import LookFields from "./LookFields.svelte";
  import { alike, catalogLook, kindOf, lookFrom, lookOf, lookToSave, offers } from "./looks";
  import { brandChoices, familiesOf, isBambu, materialChoices, otherBrands, typeFromLine } from "./materials";
  import { paint } from "./paint";
  import SpoolArt from "./SpoolArt.svelte";
  import { hueOf, onHand } from "./spools";

  const BAMBU = "Bambu Lab";
  const PLACES: [SpoolState, string][] = [
    ["sealed", "Sealed"],
    ["open", "Open"],
    ["ordered", "On the way"],
  ];

  let step = $state<"brand" | "material" | "color" | "describe" | "details">("brand");
  let brand = $state("");
  let line = $state("");
  let color = $state("");
  let look = $state.raw(lookFrom({}));
  /** The look was changed here, so it's saved for the filament. */
  let restyled = $state(false);
  let where = $state<SpoolState>("sealed");
  let refill = $state(false);
  let total = $state<number | null>(1000);
  let left = $state<number | null>(1000);
  /** The step before the details, to go back to. */
  let from = $state<"color" | "describe">("color");
  let heading = $state<HTMLElement>();
  const saver = new Saver();

  const spools = $derived(shop.data?.spools ?? []);
  const families = $derived(familiesOf(shop.catalog));
  const colors = $derived(shop.catalog.filter(c => c.line === line).sort((a, b) => hueOf(a.hex[0]) - hueOf(b.hex[0])));
  const brands = $derived(otherBrands(spools));
  const title = $derived(
    {
      brand: "Add spool",
      material: "Which material?",
      color: "Which color?",
      describe: isBambu(brand) ? "Which filament?" : "Another brand",
      details: color || line,
    }[step],
  );
  const filament = $derived({ brand: brand.trim(), line: line.trim(), color: color.trim(), hex: look.hex });
  const offer = $derived(offers(filament, shop.catalog));
  const others = $derived(alike(spools, filament).length);

  /** A filament as it looks on the shelf. */
  function drawn(of: { brand: string; line: string; color: string; hex: string[]; clear?: boolean }) {
    return lookOf(of, shop.data?.looks?.[kindOf(of)], shop.catalog);
  }
  /** Starts from how the filament already looks, unless the look was being changed here. */
  function relook() {
    if (restyled) return;
    look = lookFrom(drawn({ ...filament, clear: look.clear }));
  }
  const listedLook = (c: CatalogColor) => catalogLook(c, shop.data?.looks, shop.catalog);
  const same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();
  const like = $derived(spools.filter(s => same(s.brand, brand) && same(s.line, line) && same(s.color, color)));
  const already = $derived.by(() => {
    const here = like.filter(onHand).length;
    const coming = like.filter(s => s.state === "ordered").length;
    return listed(here && `${here} on hand`, coming && `${coming} on the way`);
  });
  const about = $derived(
    {
      brand: "Whose filament is it?",
      material: BAMBU,
      color: `${BAMBU} ${line}`,
      describe: listed(brand, line, color),
      details: [`${brand} ${color ? line : ""}`.trim(), already && `Already ${already}`].filter(Boolean).join(" · "),
    }[step],
  );

  /** Changes the step, and tells a screen reader what's on it. */
  async function go(change: () => void) {
    change();
    saver.error = "";
    await tick();
    heading?.focus();
    if (dialog.element) dialog.element.scrollTop = 0;
  }
  function forget() {
    line = color = "";
    look = lookFrom({});
    restyled = false;
  }
  const bambu = () =>
    go(() => {
      if (!isBambu(brand)) forget();
      brand = BAMBU;
      step = shop.catalog.length ? "material" : "describe";
    });
  const another = () =>
    go(() => {
      if (isBambu(brand)) {
        forget();
        brand = "";
      }
      step = "describe";
    });
  const pickLine = (name: string) =>
    go(() => {
      line = name;
      step = "color";
    });
  const pickColor = (c: CatalogColor) =>
    go(() => {
      color = c.name;
      look = lookFrom(listedLook(c));
      restyled = false;
      from = "color";
      step = "details";
    });
  const notListed = () =>
    go(() => {
      color = "";
      look = lookFrom({});
      restyled = false;
      step = "describe";
    });
  function describe(e: SubmitEvent) {
    e.preventDefault();
    if (!look.hex.length) {
      saver.error = "Pick a color too, so the spool looks right on the shelf.";
      (e.currentTarget as HTMLElement).querySelector<HTMLElement>('input[type="color"]')?.focus();
      return;
    }
    go(() => {
      from = "describe";
      step = "details";
    });
  }
  const back = () =>
    go(() => {
      if (step === "details") step = from;
      else if (step === "color") step = "material";
      else if (step === "describe" && isBambu(brand) && shop.catalog.length) step = line ? "color" : "material";
      else step = "brand";
    });

  function save(e: SubmitEvent) {
    e.preventDefault();
    // A listed color of Bambu's keeps the list's colors, whatever its saved look
    const listedColor = from === "color" ? colors.find(c => c.name === color) : undefined;
    const body = {
      ...Object.fromEntries(new FormData(e.currentTarget as HTMLFormElement)),
      brand: brand.trim(),
      line: line.trim(),
      type: typeFromLine(line.trim()),
      color: color.trim(),
      hex: listedColor?.hex ?? look.hex,
      clear: listedColor ? !!listedColor.clear : !!look.clear,
      ...(restyled && { look: lookToSave(look, offer, line) }),
      state: where,
      refill: where !== "open" && refill,
      total,
      left: where === "open" ? left : total,
    };
    saver.run(async () => {
      await post("/api/spool", body);
      await load();
      dialog.close();
    }, "Spool added");
  }
</script>

{#snippet suggestions(names: string[], current: string, pick: (name: string) => void)}
  <div class="sug">
    {#each names as name (name)}
      <button type="button" class="btn" aria-pressed={same(name, current)} onclick={() => pick(name)}>{name}</button>
    {/each}
  </div>
{/snippet}

<div class="dh">
  {#if step === "details" || step === "describe"}
    <span style="line-height:0">
      <SpoolArt look={{ ...look, line }} full={where === "open" ? (left ?? 0) / (total || 1000) : 1} />
    </span>
  {/if}
  <div>
    <!-- svelte-ignore a11y_autofocus -->
    <h2 id="dt" tabindex="-1" autofocus bind:this={heading}>{title}</h2>
    <div class="muted num" aria-live="polite">{about}</div>
  </div>
</div>

{#if step === "brand"}
  <div class="pick two whose">
    <button type="button" onclick={bambu}>
      <SpoolArt look={{ hex: ["#00AE42"], line: "PLA Basic" }} />
      <span><b>Bambu Lab</b><small>Pick the material and color</small></span>
    </button>
    <button type="button" onclick={another}>
      <SpoolArt look={{ hex: ["#F2703A"], line: "PLA Basic" }} />
      <span><b>Another brand</b><small>{brands.slice(0, 2).join(", ")} or any other</small></span>
    </button>
  </div>
{:else if step === "material"}
  <div class="mats">
    {#each families as f (f.name)}
      <section>
        <h3>{f.name}</h3>
        {@render suggestions(f.lines, line, pickLine)}
      </section>
    {/each}
  </div>
{:else if step === "color"}
  <div class="pick hues">
    {#each colors as c (c.sku + c.name)}
      <button type="button" aria-pressed={c.name === color} onclick={() => pickColor(c)}>
        <i style:background={paint(listedLook(c)).css}></i><span>{c.name}</span>
      </button>
    {/each}
  </div>
{:else if step === "describe"}
  <form id="ed" onsubmit={describe}>
    {#if !isBambu(brand) || !shop.catalog.length}
      <ListField
        class="full"
        label="Brand"
        bind:value={brand}
        options={brandChoices(spools)}
        other="Other…"
        placeholder="Who makes it?"
        required
        onchange={relook}
      />
    {/if}
    <ListField
      class="full"
      label="Material"
      bind:value={line}
      options={materialChoices(brand, shop.catalog)}
      other={isBambu(brand) ? "Not listed" : "Other…"}
      placeholder="PLA Matte"
      required
      onchange={relook}
    />
    <label class="full">
      Color name<input maxlength="60" placeholder="As it says on the box" bind:value={color} oninput={relook} />
    </label>
    <LookFields
      bind:look
      {offer}
      {line}
      onchange={() => {
        restyled = true;
        saver.error = "";
      }}
    />
    {#if restyled && others}
      <p class="full muted">Adding it also changes your {plural(others, "other spool")} of this filament.</p>
    {/if}
    <ErrorLine {saver} />
    <div class="acts">
      <button type="button" class="btn" onclick={back}>Back</button>
      <span class="sp"></span>
      <button type="button" class="btn quiet" onclick={dialog.close}>Cancel</button>
      <button class="btn go">Next</button>
    </div>
  </form>
{:else}
  <form id="ed" onsubmit={save}>
    <fieldset class="full sf">
      <legend>Status</legend>
      <div class="seg2">
        {#each PLACES as [value, name]}<label>
            <input type="radio" name="where" {value} bind:group={where} />{name}
          </label>{/each}
      </div>
    </fieldset>
    {#if where !== "open"}
      <fieldset class="full sf" aria-label="Spool or refill">
        <div class="seg2">
          {#each [[false, "On a spool"], [true, "Refill"]] as const as [value, name] (name)}<label>
              <input type="radio" name="refilled" {value} bind:group={refill} />{name}
            </label>{/each}
        </div>
      </fieldset>
    {/if}
    <label>Full spool (g)<input type="number" {@attach sums} min="1" step="any" required bind:value={total} /></label>
    {#if where === "open"}
      <label>
        Left (g)<input type="number" {@attach sums} min="0" max={total} step="any" required bind:value={left} />
      </label>
    {/if}
    <label>
      Price ($)<input name="price" type="number" {@attach sums} min="0" step="0.01" placeholder="Optional" />
    </label>
    <label class={{ full: where !== "open" }}>
      Where it's kept<input name="place" list="places" placeholder="Rack, bin 1" />
    </label>
    <details class="full more">
      <summary>More details</summary>
      <div>
        {#if where === "open"}
          <label>Opened<input name="opened" type="date" /></label>
          <label>Last dried<input name="dried" type="date" /></label>
        {/if}
        <label class="full">Link to buy again<input name="link" type="url" placeholder="https://" /></label>
        <label class="full">Notes<textarea name="note"></textarea></label>
      </div>
    </details>
    <ErrorLine {saver} />
    <div class="acts">
      <button type="button" class="btn" onclick={back}>Back</button>
      <span class="sp"></span>
      <button type="button" class="btn quiet" onclick={dialog.close}>Cancel</button>
      <button class="btn go">Add spool</button>
    </div>
  </form>
{/if}

{#if step === "brand" || step === "material" || step === "color"}
  <div class={["acts foot", { stay: step !== "brand" }]}>
    {#if step !== "brand"}
      <button type="button" class="btn" onclick={back}>Back</button>
      <button type="button" class="btn quiet" onclick={notListed}>Not listed</button>
    {/if}
    <span class="sp"></span>
    <button type="button" class="btn quiet" onclick={dialog.close}>Cancel</button>
  </div>
{/if}
