<script lang="ts">
  // The desk at the top of the page: the lamp, the name, the printer, and whatever is lying around
  import { onMount, untrack } from "svelte";
  import type { Snippet } from "svelte";
  import { prefs } from "../lib/prefs.svelte";
  import { shop } from "../store.svelte";
  import { Cats, catsAbout } from "./cats.svelte";
  import { Clutter } from "./clutter.svelte";
  import { lamp } from "./lamp.svelte";
  import LampControls from "./LampControls.svelte";
  import { Scene } from "./scene";
  import { Tilt } from "./tilt.svelte";
  import { PAINTS, TOOLS } from "./tools";

  let { children }: { children: Snippet } = $props();

  let desk: HTMLElement, canvas: HTMLCanvasElement, catLayer: HTMLElement;
  let width = $state(0);
  let scene = $state.raw<Scene>();
  let clutter = $state.raw<Clutter>();
  let cats = $state.raw<Cats>();
  let tilt = $state.raw<Tilt>();

  onMount(() => {
    const room = new Scene(desk, canvas);
    const things = new Clutter(desk);
    const pair = new Cats(desk, catLayer, things);
    const sensor = new Tilt((x, y) => room.tilt(x, y));
    [scene, clutter, cats, tilt] = [room, things, pair, sensor];
    // If the printer doesn't answer, don't wait for it
    const timer = setTimeout(() => (waited = true), 6000);
    return () => {
      clearTimeout(timer);
      for (const part of [sensor, pair, things, room]) part.destroy();
    };
  });

  $effect(() => scene?.switchLamp(lamp.on));
  $effect(() => {
    void [lamp.position, bits]; // the light moved, or there's something new that needs a shadow
    scene?.redraw();
  });
  const bits = $derived(prefs.has("clutter") ? (clutter?.bits ?? []) : []);
  $effect(() => {
    const sensor = tilt;
    void prefs.reduced;
    untrack(() => sensor?.follow());
  });

  // Tools get dealt around what's on the desk, so that has to be there first
  let waited = $state(false);
  const ready = $derived(waited || (shop.data && shop.projects && shop.data.printer.status !== "connecting"));
  $effect(() => {
    if (ready && clutter) untrack(() => clutter!.settle());
  });

  function look(tool: keyof typeof TOOLS, scale: number) {
    const width = TOOLS[tool].length + 24;
    const height = TOOLS[tool].thickness + 24;
    return {
      viewBox: `${-width / 2} ${-height / 2} ${width} ${height}`,
      width: width * scale,
      height: height * scale,
      size: Math.ceil(Math.hypot(width, height) * scale),
    };
  }
</script>

<section class="desk" bind:this={desk} bind:clientWidth={width}>
  <canvas aria-hidden="true" bind:this={canvas}></canvas>
  <svg width="0" height="0" style="position:absolute" aria-hidden="true">
    <defs>
      {#each Object.entries(PAINTS) as [name, [light, middle, dark, offset]] (name)}
        <linearGradient id="tool-{name}" x2="0" y2="1">
          <stop stop-color={light} /><stop {offset} stop-color={middle} /><stop offset="1" stop-color={dark} />
        </linearGradient>
      {/each}
    </defs>
  </svg>
  <div id="bits" class={{ in: bits.length }} aria-hidden="true">
    {#each bits as bit (bit)}
      {const art = $derived(look(bit.tool, bit.scale))}
      <div
        class="bit"
        data-bit={bit.tool}
        style:left="{bit.x}px"
        style:top="{bit.y}px"
        style:width="{art.size}px"
        style:height="{art.size}px"
      >
        <svg viewBox={art.viewBox} width={art.width} height={art.height} style:rotate="{bit.angle}deg">
          {@html TOOLS[bit.tool].draw(clutter!.color)}
        </svg>
      </div>
    {/each}
  </div>
  <div id="cat" aria-hidden="true" bind:this={catLayer}></div>

  <LampControls deskWidth={width}>
    {#if tilt?.available}
      <button
        id="tilt"
        aria-label="Light follows tilt"
        aria-pressed={tilt.on}
        title={tilt.on ? "Light follows tilt" : "Let the light follow tilt"}
        onclick={tilt.toggle}
      >
        <svg
          viewBox="0 0 16 16"
          fill="none"
          stroke="currentColor"
          stroke-width="1.6"
          stroke-linecap="round"
          stroke-linejoin="round"
          aria-hidden="true"
        >
          <rect x="5.2" y="2.6" width="5.6" height="10.8" rx="1.4" transform="rotate(16 8 8)" /><path
            d="M1.6 5.6q-.8 2.4.2 4.8M14.4 5.6q.8 2.4-.2 4.8"
          />
        </svg>
      </button>
    {/if}
  </LampControls>

  <div class="wrap">{@render children()}</div>

  {#if catsAbout()}
    <button id="treat" aria-label="Drop a cat treat" disabled={cats?.treating} onclick={cats?.treat}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <ellipse cx="12" cy="15.8" rx="4.9" ry="3.9" /><ellipse cx="5.2" cy="11.2" rx="1.9" ry="2.5" /><ellipse
          cx="9.3"
          cy="7.2"
          rx="1.9"
          ry="2.6"
        /><ellipse cx="14.7" cy="7.2" rx="1.9" ry="2.6" /><ellipse cx="18.8" cy="11.2" rx="1.9" ry="2.5" />
      </svg>
    </button>
  {/if}
</section>
