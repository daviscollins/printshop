<script lang="ts">
  // The projects as drawers in a rolling cart, three rows tall. The ones that don't fit wait on the next cart.
  import { flushSync, tick } from "svelte";
  import type { Attachment } from "svelte/attachments";
  import { reducedMotion } from "../lib/browser";
  import type { Project } from "../types";
  import Caster from "./Caster.svelte";
  import Drawer from "./Drawer.svelte";
  import { cartPage, ROWS } from "./paging";

  let {
    projects,
    at = $bindable(0),
  }: { projects: Project[]; /** Any project on the cart that's showing. */ at?: number } = $props();

  let frame: HTMLElement, cart: HTMLElement;
  let columns = $state(3);
  /** Where the cart that's rolling away starts. Its drawers stay until it's gone. */
  let leaving = $state<number | null>(null);
  let rolling = $state(false);
  const page = $derived(cartPage(projects.length, columns, at));
  const shown = $derived(cartPage(projects.length, columns, leaving ?? at));

  function measure() {
    if (!cart.clientWidth) return; // on a tab that isn't showing
    columns = getComputedStyle(cart).gridTemplateColumns.split(" ").length;
  }
  const resizes: Attachment<HTMLElement> = el => {
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  };
  $effect(() => {
    if (at && at >= projects.length) at = page.start;
  });

  /** The cart rolls off quickly, and the next one rolls in from the other side and takes its time. */
  async function turn(by: number, button?: HTMLButtonElement) {
    const before = page.start;
    at = Math.max(0, Math.min(projects.length - 1, page.start + by * page.size));
    if (page.start === before) return void (cart.style.translate = "");
    await tick();
    // A button that just ran out of carts can't keep the focus, so the other one takes it
    if (button?.disabled) frame.querySelector<HTMLElement>(".pgb:not(:disabled)")?.focus({ preventScroll: true });
    if (leaving != null) return; // already on its way out; the cart that comes in will be the latest one

    const away = innerWidth * by;
    if (!reducedMotion.matches) {
      const from = getComputedStyle(cart).translate; // it may still be rolling in
      stopRolling();
      leaving = before;
      rolling = true;
      const rollOff = cart.animate(
        { translate: [from, `${-away}px`] },
        { duration: 300, easing: "cubic-bezier(.55,0,.9,.55)", fill: "forwards" },
      );
      cart.style.translate = "";
      await rollOff.finished.catch(() => {});
    }
    flushSync(() => (leaving = null));
    if (!cart?.isConnected) return; // a search emptied the wall meanwhile
    stopRolling();
    cart.style.translate = "";
    if (cart.getBoundingClientRect().top < 0) cart.scrollIntoView({ block: "start", behavior: "instant" });
    if (reducedMotion.matches) return;
    cart
      .animate({ translate: [`${away}px`, "0px"] }, { duration: 1000, easing: "cubic-bezier(.16,.84,.3,1)" })
      .finished.then(
        () => (rolling = false),
        () => {},
      );
  }

  // A finger can push the cart to the next one. The mouse has the buttons.
  const SLOP = 10;
  const FAR_ENOUGH = 60;
  let push: { id: number; x: number; from: number; by: number; moving: boolean } | null = null;
  let pushed = false;

  function onpointerdown(e: PointerEvent) {
    pushed = false;
    push =
      e.pointerType === "touch" && e.isPrimary && page.pages > 1 && leaving == null
        ? { id: e.pointerId, x: e.clientX, from: 0, by: 0, moving: false }
        : null;
  }
  function onpointermove(e: PointerEvent) {
    if (e.pointerId !== push?.id) return;
    const by = e.clientX - push.x;
    if (!push.moving && Math.abs(by) < SLOP) return;
    if (!push.moving) {
      push.from = parseFloat(getComputedStyle(cart).translate) || 0; // it may still be rolling in
      stopRolling();
    }
    push.moving = pushed = rolling = true;
    const blocked = by > 0 ? page.page === 0 : page.page === page.pages - 1;
    push.by = blocked ? 0 : by;
    cart.style.translate = `${push.from + (blocked ? by / 5 : by)}px`;
  }
  function letGo(e: PointerEvent) {
    if (e.pointerId !== push?.id) return;
    const { by, moving } = push;
    push = null;
    if (!moving) return;
    if (e.type === "pointerup" && Math.abs(by) > FAR_ENOUGH) {
      turn(by < 0 ? 1 : -1); // it goes on from where the finger left it
      if (reducedMotion.matches) rolling = false;
    } else {
      const from = cart.style.translate;
      cart.style.translate = "";
      cart.animate({ translate: [from, "0px"] }, { duration: 250, easing: "ease-out" }).finished.then(
        () => (rolling = false),
        () => {},
      );
    }
  }
  /** Letting go over a drawer doesn't open it. */
  function onclickcapture(e: MouseEvent) {
    if (!pushed) return;
    pushed = false;
    e.stopPropagation();
    e.preventDefault();
  }

  const stopRolling = () => cart.getAnimations().forEach(a => a.cancel());

  // Carts roll past the edge of the page
  $effect(() => {
    const wall = frame.closest(".wall");
    wall?.classList.toggle("rolling", rolling);
    return () => wall?.classList.remove("rolling");
  });
</script>

<div class={["carts", { single: page.pages === 1 }]} bind:this={frame} {@attach resizes}>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="cart"
    bind:this={cart}
    {onpointerdown}
    {onpointermove}
    onpointerup={letGo}
    onpointercancel={letGo}
    {onclickcapture}
  >
    <div class="posts" aria-hidden="true">
      {#each { length: columns + 1 } as _}<i></i>{/each}
    </div>
    <!-- The other carts' drawers stay on the page, so their pictures are ready -->
    {#each projects as project, i (project.id)}
      <div class="bay2" hidden={i < shown.start || i >= shown.end}><Drawer {project} /></div>
    {/each}
    <!-- Blank ones make every cart as tall as the others -->
    {#each { length: shown.size - (shown.end - shown.start) } as _}
      <div class="bay2 nil" aria-hidden="true">
        <div class="dw"><span class="in"></span><span class="ft"></span></div>
      </div>
    {/each}
    <div class="feet" aria-hidden="true">
      {#each { length: columns + 1 } as _}<Caster />{/each}
    </div>
  </div>
  <button
    class="pgb"
    data-pg="-1"
    aria-label="Previous cart"
    disabled={page.page === 0}
    onclick={e => turn(-1, e.currentTarget)}
  >
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 5l-7 7 7 7" /></svg>
  </button>
  <button
    class="pgb"
    data-pg="1"
    aria-label="Next cart"
    disabled={page.page === page.pages - 1}
    onclick={e => turn(1, e.currentTarget)}
  >
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 5l7 7-7 7" /></svg>
  </button>
  <div class="pinfo etch num" role="status"><b>{page.label}</b><span>{page.range}</span></div>
</div>
