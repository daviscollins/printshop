<script lang="ts">
  import { TABS, shop, type Tab } from "../store.svelte";

  const names = Object.keys(TABS) as Tab[];
  let bar: HTMLElement;

  function onkeydown(e: KeyboardEvent) {
    const by = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (!by) return;
    const next = (names.indexOf(shop.tab) + by + names.length) % names.length;
    shop.showTab(names[next]);
    (bar.children[next] as HTMLElement).focus();
  }
</script>

<div
  class="tabs"
  role="tablist"
  aria-label="Section"
  tabindex="-1"
  bind:this={bar}
  style:--at={names.indexOf(shop.tab)}
  {onkeydown}
>
  {#each names as tab (tab)}
    <button
      role="tab"
      id="tab-{tab}"
      aria-controls="panel-{tab}"
      aria-selected={shop.tab === tab}
      tabindex={shop.tab === tab ? 0 : -1}
      onclick={() => shop.showTab(tab)}
    >
      {TABS[tab]}
    </button>
  {/each}
</div>
