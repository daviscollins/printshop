<script lang="ts">
  // The bar lamp: drag it along the desk, or tap it to switch it
  import type { Snippet } from "svelte";
  import { lamp, lampOver } from "./lamp.svelte";
  import LampArt from "./LampArt.svelte";

  let { deskWidth, children }: { deskWidth: number; children?: Snippet } = $props();
  const at = $derived(lampOver(deskWidth, lamp.position));
  // The rest of the page is lit by it too
  const root = document.documentElement;
  $effect.pre(() => {
    root.dataset.lamp = lamp.on ? "on" : "off";
  });
  $effect(() => {
    if (!deskWidth) return;
    const across = at.center / deskWidth;
    root.style.setProperty("--lx", (across * 100).toFixed(1) + "%");
    root.style.setProperty("--sheen", (30 - (across - 0.5) * 80).toFixed(0) + "deg");
  });

  /** Movements shorter than this, in pixels, are taps. */
  const SLOP = 4;
  let drag: { x: number; position: number } | null = null;
  let dragged = false;
  function onpointerdown(e: PointerEvent) {
    drag = { x: e.clientX, position: lamp.position };
    dragged = false;
  }
  function onpointermove(e: PointerEvent) {
    if (!drag) return;
    const distance = e.clientX - drag.x;
    if (!dragged && Math.abs(distance) < SLOP) return;
    dragged = true;
    lamp.move(drag.position + distance / at.travel);
  }
  const drop = () => (drag = null);
  /** Letting go after a drag can count as a click too. That shouldn't switch it, but the keyboard (0) always does. */
  function onclick(e: MouseEvent) {
    if (!dragged || e.detail === 0) lamp.toggle();
  }

  function onkeydown(e: KeyboardEvent) {
    const by = { ArrowLeft: -0.04, ArrowDown: -0.04, ArrowRight: 0.04, ArrowUp: 0.04 }[e.key];
    if (!by || e.target !== e.currentTarget) return;
    e.preventDefault();
    lamp.move(lamp.position + by);
  }
</script>

<!-- A quick drag leaves the lamp behind, so the pointer is followed everywhere -->
<svelte:window {onpointermove} onpointerup={drop} onpointercancel={drop} />

<div class="lampglow" style:width="{at.width * 1.6}px" style:transform="translateX({at.left - at.width * 0.3}px)"></div>
<div class="lamp">
  <div
    class="holder"
    role="slider"
    tabindex="0"
    aria-label="Lamp position"
    aria-valuemin="0"
    aria-valuemax="100"
    aria-valuenow={Math.round(lamp.position * 100)}
    style:width="{at.width}px"
    style:transform="translateX({at.left}px)"
    {onpointerdown}
    {onkeydown}
  >
    <button
      class="bar"
      aria-label="Desk lamp"
      aria-pressed={lamp.on}
      title={lamp.on ? "Turn the lamp off" : "Turn the lamp on"}
      {onclick}
    >
      <LampArt width={at.width} scale={at.scale} />
    </button>
    {@render children?.()}
  </div>
</div>
