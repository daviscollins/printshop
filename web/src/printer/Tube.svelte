<script lang="ts">
  // The filament that's being printed, on its way to the printer in a PTFE tube. It lies on the mat, behind the units
  // and the label, so it's drawn over the whole bench and needs to know where things are.
  import type { Attachment } from "svelte/attachments";
  import { isHex } from "../lib/color";
  import { NO_COLOR } from "../filament/paint";
  import type { AmsUnit } from "../types";
  import { tubePath } from "./tube";

  let { units }: { units: AmsUnit[] } = $props();
  const inUse = $derived(units.flatMap(u => u.slots).filter(slot => slot.loaded && slot.feeding));
  let tubes = $state.raw<{ id: string; path: string; color: string }[]>([]);

  const lay: Attachment<SVGElement> = svg => {
    const bench = svg.parentElement!;
    const desk = svg.closest(".desk")!;
    const slots = inUse;
    const route = () => {
      const origin = bench.getBoundingClientRect();
      const { left, right } = desk.getBoundingClientRect();
      const others = [...bench.querySelectorAll(".tape, .ams, .lite")].map(el => {
        const box = el.getBoundingClientRect();
        return { left: box.left - origin.left, right: box.right - origin.left, top: box.top - origin.top };
      });
      tubes = slots.flatMap(slot => {
        const port = bench.querySelector(`[data-port="${slot.id}"]`);
        if (!port || !slot.loaded) return [];
        const box = port.getBoundingClientRect();
        const row = port.closest("[data-aside]")?.parentElement?.getBoundingClientRect();
        const unit = port.closest(".ams")?.getBoundingClientRect();
        // From an AMS lite's feeders it runs down behind the stand, whose foot is drawn 6 short of 326 high
        const stand = port.closest(".lite")?.querySelector(".art > svg:last-of-type")?.getBoundingClientRect() ?? box;
        const path = tubePath({
          x: box.left + box.width / 2 - origin.left,
          y: (row ? row.bottom - 10 : unit ? unit.bottom : stand.bottom - (stand.height * 6) / 326) - origin.top,
          left: left - origin.left,
          right: right - origin.left,
          beside: row && unit ? { left: unit.left - origin.left, right: unit.right - origin.left } : undefined,
          others,
        });
        const color = slot.hex.find(isHex) ?? NO_COLOR;
        return [{ id: slot.id, path, color }];
      });
    };
    const resized = new ResizeObserver(route);
    for (const el of [bench, desk, ...bench.querySelectorAll(".tape, .own")]) resized.observe(el);
    return () => resized.disconnect();
  };
</script>

<svg class="tubes" width="1" height="1" aria-hidden="true" {@attach lay}>
  {#each tubes as { id, path, color } (id)}
    <g style:--f={color}>
      <path class="cast" d={path} />
      <g class="wall">
        {#each ["rim", "bore", "fil", "haze", "glint"] as part (part)}<path class={part} d={path} />{/each}
      </g>
    </g>
  {/each}
</svg>
