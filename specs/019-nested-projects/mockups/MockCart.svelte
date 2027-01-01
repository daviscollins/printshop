<script lang="ts">
  // Mockup only: the real cart's frame, with groups among the drawers
  import Caster from "../projects/Caster.svelte";
  import Drawer from "../projects/Drawer.svelte";
  import Glass from "../projects/Glass.svelte";
  import type { Project } from "../types";
  import GroupDrawer from "./GroupDrawer.svelte";

  export interface Group {
    name: string;
    inside: Project[];
    count: number;
  }
  let {
    groups,
    projects,
    look,
    opengroup,
    tight = false,
  }: { tight?: boolean; groups: Group[]; projects: Project[]; look: "a" | "b"; opengroup: (g: Group) => void } = $props();

  let cart = $state<HTMLElement>();
  let columns = $state(3);
  $effect(() => {
    const measure = () => (columns = getComputedStyle(cart!).gridTemplateColumns.split(" ").length);
    const observer = new ResizeObserver(measure);
    observer.observe(cart!);
    return () => observer.disconnect();
  });
  // In a card the cart is only as tall as what's in it
  const blanks = $derived(
    tight
      ? (columns - ((groups.length + projects.length) % columns)) % columns
      : Math.max(0, columns * 3 - groups.length - projects.length),
  );
</script>

<div class="carts single">
  <div class="cart" bind:this={cart} style:grid-template-rows={tight ? "none" : null}>
    <div class="posts" aria-hidden="true">
      {#each { length: columns + 1 } as _}<i></i>{/each}
    </div>
    {#each groups as g (g.name)}
      <div class="bay2"><GroupDrawer {...g} {look} open={() => opengroup(g)} /></div>
    {/each}
    {#each projects.slice(0, columns * 3 - groups.length) as project (project.id)}
      <div class="bay2"><Drawer {project} near /></div>
    {/each}
    {#each { length: blanks } as _}
      <div class="bay2 nil" aria-hidden="true">
        <div class="dw"><span class="in"></span><span class="ft"><Glass /></span></div>
      </div>
    {/each}
    <div class="feet" aria-hidden="true">
      {#each { length: columns + 1 } as _}<Caster />{/each}
    </div>
  </div>
</div>
