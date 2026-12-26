<script lang="ts">
  // Adding a spool: whose it is, which one, then how it is now. Bambu's are picked from the catalog.
  // Other brands, and Bambu colors that aren't in it, are described by hand.
  import { tick } from "svelte";
  import { post } from "../lib/api";
  import { isHex } from "../lib/color";
  import { dialog } from "../lib/dialog.svelte";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { listed } from "../lib/format";
  import { Saver } from "../lib/save.svelte";
  import { load, shop } from "../store.svelte";
  import type { CatalogColor, SpoolState } from "../types";
  import { COMMON, familiesOf, isBambu, otherBrands, typeFromLine } from "./materials";
  import { NO_COLOR, paint } from "./paint";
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
  let hex = $state.raw<string[]>([]);
  let clear = $state(false);
  let where = $state<SpoolState>("sealed");
  let total = $state<number | null>(1000);
  let left = $state<number | null>(1000);
  /** The step before the details, to go back to. */
  let from = $state<"color" | "describe">("color");
  let heading = $state<HTMLElement>();
  let colorField = $state<HTMLElement>();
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
    hex = [];
    clear = false;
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
      hex = c.hex;
      clear = !!c.clear;
      from = "color";
      step = "details";
    });
  const notListed = () =>
    go(() => {
      color = "";
      hex = [];
      clear = false;
      step = "describe";
    });
  function describe(e: SubmitEvent) {
    e.preventDefault();
    if (!hex.length) {
      saver.error = "Pick a color too, so the spool looks right on the shelf.";
      colorField?.focus();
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
    const body = {
      ...Object.fromEntries(new FormData(e.currentTarget as HTMLFormElement)),
      brand: brand.trim(),
      line: line.trim(),
      type: typeFromLine(line.trim()),
      color: color.trim(),
      hex,
      clear,
      state: where,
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
      <SpoolArt look={{ hex, clear, line }} full={where === "open" ? (left ?? 0) / (total || 1000) : 1} />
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
        <i style:background={paint(c).css}></i><span>{c.name}</span>
      </button>
    {/each}
  </div>
{:else if step === "describe"}
  <form id="ed" onsubmit={describe}>
    {#if !isBambu(brand) || !shop.catalog.length}
      <div class="full">
        <label>
          Brand<input list="brands" required maxlength="60" placeholder="Who makes it?" bind:value={brand} />
        </label>
        {@render suggestions(brands, brand, name => (brand = name))}
      </div>
    {/if}
    <div class="full">
      <label>Material<input required maxlength="60" placeholder="PLA Matte" bind:value={line} /></label>
      {#if !isBambu(brand)}{@render suggestions(COMMON, line, name => (line = name))}{/if}
    </div>
    <label>Color name<input maxlength="60" placeholder="As it says on the box" bind:value={color} /></label>
    <label>
      {hex.length ? "Color" : "Color (not picked yet)"}<input
        type="color"
        bind:this={colorField}
        value={isHex(hex[0] ?? "") ? hex[0] : NO_COLOR}
        oninput={e => {
          hex = [e.currentTarget.value.toUpperCase()];
          clear = false;
          saver.error = "";
        }}
      />
    </label>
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
    <label>Full spool (g)<input type="number" min="1" step="any" required bind:value={total} /></label>
    {#if where === "open"}
      <label>Left (g)<input type="number" min="0" max={total} step="any" required bind:value={left} /></label>
    {/if}
    <label>Price ($)<input name="price" type="number" min="0" step="0.01" placeholder="Optional" /></label>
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
