<script lang="ts">
  // Projects and groups as drawers in a rolling cart, three rows tall. The ones that don't fit wait on the next cart.
  import { flushSync, tick } from "svelte";
  import type { Attachment } from "svelte/attachments";
  import { replay } from "../lib/browser";
  import { prefs } from "../lib/prefs.svelte";
  import { peelOut, type Puff, skidIn, smokeOf } from "./burnout";
  import Caster from "./Caster.svelte";
  import Drawer from "./Drawer.svelte";
  import Glass from "./Glass.svelte";
  import GroupDrawer from "./GroupDrawer.svelte";
  import type { Item } from "./groups";
  import { cartPage, ROWS } from "./paging";

  interface Props {
    items: Item[];
    /** Any of them that's on the cart that's showing. */
    at?: number;
    /** Say which groups each is in. */
    placed?: boolean;
    /** It stands in a group's card, and is only as tall as it has to be. */
    inCard?: boolean;
  }
  let { items, at = $bindable(0), placed = false, inCard = false }: Props = $props();

  let frame: HTMLElement, cart: HTMLElement;
  let columns = $state(3);
  /** Where the cart that's rolling away starts. Its drawers stay until it's gone. */
  let leaving = $state<number | null>(null);
  let rolling = $state(false);
  let smoke = $state.raw<{ puffs: Puff[] } | null>(null);
  let moves: Animation[] = [];
  const noun = $derived(items.some(item => item.group) ? "drawer" : "project");
  const page = $derived(cartPage(items.length, columns, at, noun));
  const shown = $derived(cartPage(items.length, columns, leaving ?? at, noun));
  const isShort = $derived(inCard && page.pages === 1);
  const blanks = $derived.by(() => {
    const count = shown.end - shown.start;
    return (isShort ? Math.ceil(count / columns) * columns : shown.size) - count;
  });
  /** The drawers of this cart and those beside it, whose pictures are then ready. More would only take time. */
  const near = $derived(
    items.map((item, i) => ({ item, i })).slice(Math.max(0, shown.start - shown.size), shown.end + shown.size),
  );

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
    if (at && at >= items.length) at = page.start;
  });

  /** The cart burns rubber and is gone, and the next one skids in from the other side. */
  async function turn(by: number, button?: HTMLButtonElement) {
    const before = page.start;
    at = Math.max(0, Math.min(items.length - 1, page.start + by * page.size));
    if (page.start === before) return void (cart.style.translate = "");
    await tick();
    // A button that just ran out of carts can't keep the focus, so the other one takes it
    if (button?.disabled) frame.querySelector<HTMLElement>(".pgb:not(:disabled)")?.focus({ preventScroll: true });
    if (leaving != null) return; // already on its way out; the cart that comes in will be the latest one

    if (!prefs.reduced) {
      leaving = before;
      rolling = true;
      smoke = { puffs: smokeOf(cart, frame, by) };
      const old = moves;
      moves = peelOut(cart, by); // from where it is, so before the old ones stop
      for (const move of old) move.cancel();
      cart.style.translate = "";
      await moves[0].finished.catch(() => {});
    }
    flushSync(() => (leaving = null));
    if (!cart?.isConnected) return; // a search emptied the wall meanwhile
    stopRolling();
    cart.style.translate = "";
    if (cart.getBoundingClientRect().top < 0) cart.scrollIntoView({ block: "start", behavior: "instant" });
    if (prefs.reduced) {
      rolling = false;
      if (!prefs.still) replay(cart, "turn"); // the next one only fades in
      return;
    }
    moves = skidIn(cart, by);
    moves[0].finished.then(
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
    } else {
      const from = cart.style.translate;
      cart.style.translate = "";
      if (prefs.still) return void (rolling = false);
      moves = [cart.animate({ translate: [from, "0px"] }, { duration: 250, easing: "ease-out" })];
      moves[0].finished.then(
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

  function stopRolling() {
    for (const move of moves) move.cancel();
    moves = [];
  }
  /** Takes the smoke away once it has cleared. */
  const clears: Attachment<HTMLElement> = el => {
    const mine = smoke;
    Promise.all(el.getAnimations({ subtree: true }).map(a => a.finished)).then(
      () => smoke === mine && (smoke = null),
      () => {},
    );
  };

  // Carts roll past the edge of the page
  $effect(() => {
    const wall = frame.closest("dialog, .wall");
    wall?.classList.toggle("rolling", rolling);
    return () => wall?.classList.remove("rolling");
  });
</script>

<div class={["carts", { single: page.pages === 1, short: isShort }]} bind:this={frame} {@attach resizes}>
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
    {#each near as { item, i } (item.id)}
      <div class="bay2" hidden={i < shown.start || i >= shown.end}>
        {#if item.group}<GroupDrawer group={item.group} {inCard} />
        {:else}<Drawer project={item.project} {placed} {inCard} />{/if}
      </div>
    {/each}
    <!-- Blank ones make every cart as tall as the others -->
    {#each { length: blanks } as _}
      <div class="bay2 nil" aria-hidden="true">
        <div class="dw"><span class="in"></span><span class="ft"><Glass /></span></div>
      </div>
    {/each}
    <div class="feet" aria-hidden="true">
      {#each { length: columns + 1 } as _}<Caster />{/each}
    </div>
  </div>
  {#key smoke}
    {#if smoke}
      <div class="smoke" aria-hidden="true" {@attach clears}>
        {#each smoke.puffs as p}
          <i
            style:left="{p.x}px"
            style:top="{p.y}px"
            style:--size="{p.size}px"
            style:--dx="{p.dx}px"
            style:--dy="{p.dy}px"
            style:animation-delay="{p.delay}ms"
          ></i>
        {/each}
      </div>
    {/if}
  {/key}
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
