<script lang="ts">
  // Jumps to a moment that would otherwise take a wizard or a wait. Only in the demo.
  import { onMount } from "svelte";
  import { post } from "../lib/api";
  import { attempt, load } from "../store.svelte";
  import { SCENES, type Scene } from "./scenarios";

  let { first }: { first: Scene | null } = $props();
  // svelte-ignore state_referenced_locally
  let shown = $state<Scene>(first ?? "standard");

  const show = (scene: Scene) =>
    attempt(async () => {
      await post("/api/demo/scene", { scene });
      shown = scene;
      const url = new URL(location.href);
      url.searchParams.set("scene", scene);
      history.replaceState(history.state, "", url);
      await load();
    });

  // How long the part on the desk took to be fully visible, counted from opening the page
  const GIVE_UP = 20_000;
  let took = $state(0);
  onMount(() => {
    let frame = 0;
    const look = () => {
      const canvas = document.querySelector(".live3 canvas");
      if (canvas && getComputedStyle(canvas).opacity === "1") took = performance.now();
      else if (performance.now() < GIVE_UP) frame = requestAnimationFrame(look);
    };
    if (!document.hidden) look(); // nothing is drawn in a hidden tab, so the figure would mean nothing
    return () => cancelAnimationFrame(frame);
  });
</script>

<div class="scenes" role="group" aria-label="Demo scenes">
  {#each Object.entries(SCENES) as [scene, name] (scene)}
    <button class="chip" aria-pressed={shown === scene} onclick={() => show(scene as Scene)}>{name}</button>
  {/each}
  {#if took}<output>Part shown after {(took / 1000).toFixed(2)} s</output>{/if}
</div>

<style>
  .scenes {
    position: fixed;
    z-index: 50;
    left: 50%;
    bottom: calc(14px + env(safe-area-inset-bottom));
    translate: -50%;
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 8px;
    width: max-content;
    max-width: calc(100vw - 16px);
    padding: 8px;
    border-radius: 26px;
    background: #d5d9e0;
    box-shadow: 0 6px 22px #0009;
  }

  output {
    align-self: center;
    padding-inline: 8px;
    font-variant-numeric: tabular-nums;
  }
</style>
