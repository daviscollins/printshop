<script module lang="ts">
  let pen: CanvasRenderingContext2D | null;
  /** How wide a word is in the label's lettering, which isn't the same on every device. Measured small, since some fonts
      space small letters wider. */
  function widthOf(word: string, size: number) {
    if (!pen) {
      pen = document.createElement("canvas").getContext("2d")!;
      pen.font = `700 7px ${getComputedStyle(document.documentElement).getPropertyValue("--din")}`;
    }
    return (pen.measureText(word).width * size) / 7;
  }
</script>

<script lang="ts">
  // A spool that's still in its box
  import type { Look } from "../types";
  import { boxLabel, paint } from "./paint";

  let { look }: { look: Look } = $props();
  const label = $derived(boxLabel(look.line, widthOf));
</script>

<span class="box" aria-hidden="true">
  <span><u style:font-size="{label.size}px">{label.text}</u><em style:--c={paint(look).css}></em></span>
</span>
