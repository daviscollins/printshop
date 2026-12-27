<script lang="ts">
  // The golden light around a spool that prints on with nothing left. Its parent has to be positioned.
  import type { Attachment } from "svelte/attachments";
  import { prefs } from "../lib/prefs.svelte";
  import { auraOn, type Place } from "./aura";

  interface Props {
    /** Where the spool is in the parent. */
    place: (parent: HTMLElement) => Place;
    reach: number;
    /** Light the whole parent, behind everything in it, instead of putting a halo around the spool. */
    whole?: boolean;
  }
  let { place, reach, whole = false }: Props = $props();

  const shine: Attachment<HTMLCanvasElement> = canvas => {
    const still = prefs.reduced;
    const parent = canvas.parentElement!;
    let frame = 0;
    let seen = false;
    let draw: ReturnType<typeof auraOn> = null;

    function measure() {
      const spool = place(parent);
      if (!whole) {
        const width = spool.width + reach * 2;
        const height = spool.height + reach * 2;
        Object.assign(canvas.style, {
          left: `${spool.x - width / 2}px`,
          top: `${spool.y - height / 2}px`,
          width: `${width}px`,
          height: `${height}px`,
        });
        spool.x = width / 2;
        spool.y = height / 2;
      }
      draw = canvas.clientWidth ? auraOn(canvas, spool, reach, !whole) : null;
      draw?.(still ? 2.4 : performance.now() / 1000);
    }
    function turn(now: number) {
      draw?.(now / 1000);
      frame = seen && !still ? requestAnimationFrame(turn) : 0;
    }
    const resized = new ResizeObserver(measure);
    resized.observe(parent);
    const inView = new IntersectionObserver(entries => {
      seen = entries.at(-1)!.isIntersecting;
      if (seen && !still) frame ||= requestAnimationFrame(turn);
    });
    inView.observe(canvas);
    return () => {
      resized.disconnect();
      inView.disconnect();
      cancelAnimationFrame(frame);
      canvas.getContext("webgl2")?.getExtension("WEBGL_lose_context")?.loseContext(); // browsers allow only so many
    };
  };
</script>

{#key prefs.reduced}<canvas class={["aura", { whole }]} aria-hidden="true" {@attach shine}></canvas>{/key}
