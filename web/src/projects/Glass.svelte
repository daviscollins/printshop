<script module lang="ts">
  /** Every drawer is the same size, so the ones on the next cart know theirs before they show. */
  const size = $state({ width: 0, height: 0 });
  const isDark = () => document.documentElement.dataset.lamp === "off";
  const lamp = $state({ dark: isDark() });
  new MutationObserver(() => (lamp.dark = isDark())).observe(document.documentElement, {
    attributeFilter: ["data-lamp"],
  });
  const TOUCHES = ["pointerenter", "pointerleave", "focus", "blur", "transitionrun"] as const;
</script>

<script lang="ts">
  // The front of a drawer, see glass.ts
  import type { Attachment } from "svelte/attachments";
  import { drawFront, never, placeOf, soon } from "./glass";

  interface Props {
    /** The picture behind it, once it has loaded. */
    model?: HTMLImageElement | null;
    photo?: boolean;
  }
  let { model = null, photo = false }: Props = $props();
  let ready = $state(false);

  /** Where projects.css and photos.css have the model now. */
  function modelNow(image: HTMLImageElement, width: number, height: number) {
    const style = getComputedStyle(image);
    const grown = parseFloat(style.scale) || 1;
    const risen = parseFloat(style.translate.split(" ")[1]) || 0;
    const fit = Math.min((height * 0.84) / image.naturalHeight, (width * (photo ? 0.5 : 0.96)) / image.naturalWidth);
    const half = (fit * grown) / 2;
    return {
      image,
      at: [width * (photo ? 0.73 : 0.5), height * 0.33 + risen, image.naturalWidth * half, image.naturalHeight * half],
    } as { image: HTMLImageElement; at: [number, number, number, number] };
  }

  const glass: Attachment<HTMLCanvasElement> = canvas => {
    const front = canvas.parentElement!;
    const drawer = canvas.closest<HTMLElement>(".dw")!;
    const draw = () => {
      const { width, height } = size;
      const place = placeOf(getComputedStyle(front).transform, width, height);
      ready = drawFront(canvas, {
        width,
        height,
        place,
        model: model?.naturalWidth ? modelNow(model, width, height) : null,
        open: Math.max(0, Math.min(1, new DOMMatrix(getComputedStyle(front).transform).m42 / 34)),
        dark: lamp.dark,
      });
    };

    // Follows the drawer for as long as anything in it moves
    let frame = 0;
    let still = 0;
    const follow = () => {
      draw();
      still = drawer.getAnimations({ subtree: true }).some(a => a.playState === "running") ? 0 : still + 1;
      frame = still < 3 ? requestAnimationFrame(follow) : 0;
    };
    const wake = () => {
      still = 0;
      if (canvas.clientWidth) frame ||= requestAnimationFrame(follow);
    };

    const resizes = new ResizeObserver(() => {
      if (!canvas.clientWidth) return; // on another cart or tab
      size.width = canvas.clientWidth;
      size.height = canvas.clientHeight;
    });
    resizes.observe(canvas);
    const classes = new MutationObserver(wake);
    classes.observe(drawer, { attributeFilter: ["class"] });
    for (const touch of TOUCHES) drawer.addEventListener(touch, wake);
    $effect(() => {
      void [model, photo, lamp.dark];
      if (size.width && size.height) soon(draw);
    });
    return () => {
      cancelAnimationFrame(frame);
      never(draw);
      resizes.disconnect();
      classes.disconnect();
      for (const touch of TOUCHES) drawer.removeEventListener(touch, wake);
      canvas.width = 0; // Safari holds on to the memory otherwise
    };
  };
</script>

<canvas class={["glass", { ready }]} aria-hidden="true" {@attach glass}></canvas>
