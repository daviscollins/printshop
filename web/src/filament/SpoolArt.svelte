<script lang="ts">
  // A spool from the side
  import { fleckLayers } from "../desk/textures";
  import type { Look } from "../types";
  import { paint } from "./paint";

  let { look, full = 1 }: { look: Partial<Look>; full?: number } = $props();
  const p = $derived(paint(look, full));
</script>

<span
  class={["spool", look.clear && "clear", p.glow && "glow", p.turn && "shifts"]}
  style:--glow={p.glow}
  aria-hidden="true"
>
  <i
    style:--c={p.face}
    style:--turn={p.turn}
    style:--flecks={fleckLayers(p.flecks)}
    style:--r={p.radius.toFixed(1)}
    style:--sh={p.dark ? p.shine * 0.55 : p.shine}
    style:--ln={p.dark ? "#ffffff1f" : "#00000024"}
  ></i>
</span>
