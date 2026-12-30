<script lang="ts">
  // The turntable in a card: shows a model in 3D, layer by layer, in any filament, or next to another file of the same piece
  import { untrack } from "svelte";
  import SpoolArt from "../filament/SpoolArt.svelte";
  import { spoolName } from "../filament/spools";
  import { messageOf, thumbUrl } from "../lib/api";
  import { prefs } from "../lib/prefs.svelte";
  import { grams } from "../lib/format";
  import { fileName, isPrinting } from "../projects/projects";
  import { shop } from "../store.svelte";
  import type { Look, ModelFile, Piece } from "../types";
  import { canShow3d } from "./gpu";
  import { cutAt, layersIn, printedLayers } from "./layers";
  import { isDrawable, loadModel, type GpuModel } from "./models";
  import { fileLooks } from "./palette";
  import { plateOf } from "./plates";
  import { turntable } from "./turntable";
  import { ModelView } from "./view";

  interface Props {
    pieces: Piece[];
    /** Paths of the files that are folded open. */
    open?: ReadonlySet<string>;
    /** The path of the one to start with. */
    first?: string;
  }
  let { pieces, open, first }: Props = $props();

  interface Choice {
    file: ModelFile;
    piece: Piece;
  }
  const choices = $derived<Choice[]>(
    pieces.flatMap(piece => piece.files.filter(isDrawable).map(file => ({ file, piece }))),
  );

  /** The best one to start with: asked for, printing now, folded open, or standing for the piece that changed last. */
  const suggest = () =>
    choices.find(c => c.file.path === first) ??
    choices.find(c => isPrinting(c.file)) ??
    choices.find(c => open?.has(c.file.path)) ??
    choices.find(c => c.file.path === c.piece.front) ??
    choices[0];

  let picked = $state.raw(untrack(suggest)?.file);
  /** The plate that was picked. Until then it's the one that's printing, or the first. */
  let plate = $state<number>();
  /** The one that's picked, as it is now. Renaming the project changes its path, and saving it again its fingerprint. */
  const current = $derived<Choice | undefined>(
    choices.find(c => c.file.path === picked?.path) ??
      choices.find(c => c.file.sha === picked?.sha) ??
      untrack(suggest),
  );
  const fileKey = $derived(current && (current.file.sha ?? current.file.path));

  export function show(path: string) {
    if (current?.file.path === path) return;
    picked = choices.find(c => c.file.path === path)?.file ?? picked;
    plate = undefined;
  }

  let canvas = $state<HTMLCanvasElement>();
  let supported = $state(canShow3d());
  let message = $state("Reading the model");
  let loading = $state(true);
  let view: ModelView | undefined;
  let model = $state.raw<GpuModel>();
  /** Goes up when the graphics device was lost, to start over. */
  let restarts = $state(0);

  const size = $derived(model?.size.map(mm => (mm < 10 ? mm.toFixed(1) : Math.round(mm))).join(" × ") + " mm");
  const layerHeight = $derived(model?.info.layerHeight ?? 0.2);
  const layers = $derived(model ? layersIn(model.size[2], layerHeight) : 1);
  const job = $derived(shop.data?.printer.status === "online" ? shop.data.printer.job : null);
  const progress = $derived(
    model && job && current && isPrinting(current.file) && model.plate === plateOf(job, model.info.plates)
      ? printedLayers(job, model.size[2], layerHeight)
      : null,
  );

  // ── Loading ──

  $effect(() => {
    void [fileKey, restarts];
    const wanted = plate;
    const target = canvas;
    if (!target || !supported) return;
    let cancelled = false;
    // The card lands first, then the model gets read
    const timer = setTimeout(
      () => load(target, wanted, () => cancelled),
      untrack(() => (model || restarts ? 0 : 340)),
    );
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  });
  $effect(() => close);

  function close() {
    view?.close();
    view = undefined;
    playback = null;
    playing = false;
  }

  async function load(target: HTMLCanvasElement, wanted: number | undefined, cancelled: () => boolean) {
    if (!current) return;
    const { file } = current;
    stop();
    loading = true;
    if (!model) message = "Reading the model";
    try {
      const loaded = await loadModel(file, wanted ?? (info => (isPrinting(file) ? plateOf(job, info.plates) : 0)));
      if (cancelled()) return;
      const isFirst = !view;
      const showing = view ?? (await ModelView.create(target, { tick, onlost }));
      if (cancelled()) return isFirst ? showing.close() : undefined;

      view = showing;
      model = loaded;
      looks = fileLooks(file, loaded.info);
      slot = Math.min(...loaded.slots);
      other = "";
      legend = null;
      message = "";
      loading = false;
      view.glow = 0;
      view.show(loaded, looks);
      const end = progress?.layer ?? layers;
      if (isFirst && !prefs.reduced) {
        goTo(1);
        play(end, 1700);
      } else goTo(end);
    } catch (e) {
      if (cancelled()) return;
      if (!canShow3d()) {
        supported = false;
        return;
      }
      console.error(e);
      close();
      model = undefined;
      message = messageOf(e);
    }
  }

  function onlost() {
    close();
    model = undefined;
    restarts++;
  }

  // ── Layers ──

  let layer = $state(1);
  let playing = $state(false);
  let playback: { end: number; duration: number; progress: number } | null = null;

  function goTo(to: number) {
    layer = to;
    if (!view) return;
    view.cut = cutAt(to, layers, layerHeight);
    view.touch();
  }
  function play(end: number, duration: number) {
    if (!view) return;
    playback = { end, duration, progress: 0 };
    playing = true;
    view.touch();
  }
  function stop() {
    playback = null;
    playing = false;
    view?.touch();
  }

  /** Runs before each frame: prints another bit, or lets the last layer cool down. */
  function tick(now: number, elapsed: number) {
    if (!view) return false;
    if (playback) {
      playback.progress = Math.min(1, playback.progress + elapsed / playback.duration);
      view.glow = Math.min(1, view.glow + elapsed / 200);
      view.nozzle = [Math.sin(now * 0.0061) * 0.95, Math.sin(now * 0.0098 + 1.3) * 0.95];
      const done = playback.progress === 1;
      goTo(Math.max(1, Math.ceil(1 + (playback.end - 1) * playback.progress)));
      if (done) stop();
      return true;
    }
    if (view.glow <= 0) return false;
    view.glow = Math.max(0, view.glow - elapsed / 900);
    return true;
  }

  // ── Filament ──

  type Paint = Look & { /** The spool from the library it shows. */ spool?: string };
  let looks = $state.raw<Paint[]>([]);
  let slot = $state(0);
  const original = $derived(model && current ? fileLooks(current.file, model.info) : []);

  /** One spool of each filament that's here or on the way. */
  const spools = $derived.by(() => {
    const seen = new Set<string>();
    return (shop.data?.spools ?? [])
      .filter(s => {
        const key = s.line + s.hex.join();
        if (!s.hex.length || !(s.left > 0 || s.state === "ordered") || seen.has(key)) return false;
        seen.add(key);
        return true;
      })
      .sort((a, b) => a.line.localeCompare(b.line));
  });

  function paint(look: Paint) {
    looks = Object.assign([...looks], { [slot]: look });
    view?.paint(looks);
  }

  // ── Comparing ──

  const others = $derived(current ? current.piece.files.filter(v => v !== current.file && isDrawable(v)) : []);
  let other = $state("");
  let legend = $state.raw<{ message: string } | { here: string; there: string } | null>(null);

  async function compare() {
    const base = model;
    const second = others.find(v => v.path === other);
    if (!base || !current || !second) {
      legend = null;
      view?.compare(null);
      return;
    }
    const { file, piece } = current;
    const there = fileName(second, piece);
    legend = { message: "Reading the other file" };
    try {
      const shape = await loadModel(second, base.plate);
      if (model !== base || other !== second.path) return; // something else was picked meanwhile
      const same = shape.checksum === base.checksum && shape.count === base.count;
      view?.compare(same ? null : shape);
      legend = same
        ? { message: `Same shape as ${there}. Only the settings are different.` }
        : { here: fileName(file, piece), there };
    } catch (e) {
      if (model === base) legend = { message: messageOf(e) };
    }
  }
</script>

{#if current && supported}
  {const name = $derived(fileName(current.file, current.piece))}
  <section class={["st3", { ready: model }]} aria-label="3D view">
    <div class="vw">
      {#if current.file.thumb && current.file.sha && !model}<img
          class="ph3"
          src={thumbUrl(current.file.sha)}
          alt=""
        />{/if}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_interactive_element_to_noninteractive_role -->
      <canvas tabindex="0" role="img" aria-label="3D model of {name}" bind:this={canvas} {@attach turntable(() => view)}
      ></canvas>
      <div class="vt">
        {#if model}
          <b>{name}</b>
          <span class={{ live: progress }}>
            {progress ? `Printing, ${progress.sure ? "" : "about "}layer ${progress.layer} of ${layers}` : size}
          </span>
        {/if}
      </div>
      <p class="vm" role="status">{message}</p>
    </div>
    <div class={["rail", { off: loading }]}>
      <button class="btn" onclick={() => (playing ? stop() : play(layers, Math.min(11_000, 3500 + layers * 22)))}>
        {playing ? "Stop playing" : "Play layers"}
      </button>
      <input
        type="range"
        min="1"
        max={layers}
        value={layer}
        aria-label="Layer"
        style:--p={layers > 1 ? (layer - 1) / (layers - 1) : 1}
        oninput={e => {
          stop();
          goTo(e.currentTarget.valueAsNumber);
        }}
      />
      <output class="num">
        {#if model}Layer {layer} of {layers}, {(layer * layerHeight).toFixed(1)} mm{/if}
      </output>
    </div>
    <div class="opt">
      <div class="sw3" role="group" aria-label="See it in another filament">
        {#if model}
          {const used = $derived(looks[slot]?.spool)}
          {#if model.slots.length > 1}
            {#each model.slots as s (s)}
              <button
                class="part"
                aria-pressed={s === slot}
                title="Color {s + 1} in this file"
                aria-label="Change color {s + 1}"
                onclick={() => (slot = s)}
              >
                <SpoolArt look={looks[s] ?? looks[0]} full={1} />
              </button>
            {/each}
            <i class="gap"></i>
          {/if}
          {const asInFile = $derived(original[slot] ?? original[0])}
          <button
            aria-pressed={!used}
            title="As in the file"
            aria-label="As in the file"
            onclick={() => paint(asInFile)}
          >
            <SpoolArt look={asInFile} full={1} />
          </button>
          {#each spools as s (s.id)}
            {const label = $derived(`${spoolName(s)}, ${s.line}`)}
            <button
              aria-pressed={used === s.id}
              title="{label}, {s.state === 'ordered' ? 'on the way' : grams(s.left) + ' left'}"
              aria-label={label}
              onclick={() => paint({ hex: s.hex, split: s.split, line: s.line, clear: s.clear, spool: s.id })}
            >
              <SpoolArt look={s} full={1} />
            </button>
          {/each}
        {/if}
      </div>
      {#if model && others.length}
        <select aria-label="Compare with another file" bind:value={other} onchange={compare}>
          <option value="">Compare with</option>
          {#each others as v (v.path)}<option value={v.path}>{fileName(v, current.piece)}</option>{/each}
        </select>
      {/if}
      {#if model && model.info.plates.length > 1}
        <select aria-label="Plate" bind:value={() => plate ?? model?.plate, picked => (plate = picked)}>
          {#each model.info.plates as p, i}<option value={i}>Plate {p.number}</option>{/each}
        </select>
      {/if}
    </div>
    {#if legend}
      <p class="lg">
        {#if "message" in legend}{legend.message}{:else}<i style="background:#0a9aa5"></i>Only in {legend.here}
          <i style="background:#d8392b"></i>Only in {legend.there}{/if}
      </p>
    {/if}
  </section>
{:else if current && !isSecureContext && shop.data && !shop.data.site}
  <p class="muted" style="font-size:14px">
    {#if shop.data.local_https}
      The 3D view needs https. <a class="lnk" href="/https">Turn it on for this device</a>
    {:else}
      The 3D view needs https. To turn it on, run <code>LOCAL_HTTPS=1 ./setup.sh</code> on the server.
    {/if}
  </p>
{:else if current && !isSecureContext && shop.data?.site}
  <p class="muted" style="font-size:14px">
    The 3D view needs the secure address: <a class="lnk" href="https://{shop.data.site}/projects">
      open {shop.data.site}
    </a>
  </p>
{/if}
