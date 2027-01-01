<script lang="ts">
  // Mockup only: how a group could look on the cart. A: several models behind one front. B: three small drawers.
  import { thumbUrl } from "../lib/api";
  import Glass from "../projects/Glass.svelte";
  import type { Project } from "../types";

  let { name, inside, count, look, open }: { name: string; inside: Project[]; count: number; look: "a" | "b"; open: () => void } =
    $props();
  const shown = $derived(inside.filter(p => p.cover).slice(0, 3));
  let model = $state.raw<HTMLImageElement | null>(null);
  let together = $state("");

  // The models stand side by side in one picture, which the glass front then bends like any other
  $effect(() => {
    if (look !== "a" || !shown.length) return;
    Promise.all(
      shown.map(p => {
        const img = new Image();
        img.src = thumbUrl(p.cover!);
        return img.decode().then(() => img);
      }),
    ).then(images => {
      const canvas = document.createElement("canvas");
      canvas.width = 900;
      canvas.height = 300;
      const pen = canvas.getContext("2d")!;
      const room = 840 / images.length;
      images.forEach((img, i) => {
        const fit = Math.min(300 / img.naturalHeight, (room * 0.86) / img.naturalWidth);
        const w = img.naturalWidth * fit;
        const h = img.naturalHeight * fit;
        pen.drawImage(img, 30 + room * i + (room - w) / 2, 300 - h, w, h);
      });
      together = canvas.toDataURL();
    });
  });
</script>

<button class={["dw", "grp", look]} onclick={open}>
  {#if look === "a"}
    <span class="in">
      {#if together}<img src={together} alt="" onload={e => (model = e.currentTarget as HTMLImageElement)} />{/if}
    </span>
    <span class="ft">
      <Glass {model} />
      <span class="card"><b>{name}</b><span>{count} projects</span></span>
    </span>
  {:else}
    <span class="in"></span>
    <span class="minis">
      {#each shown as p (p.id)}
        <span class="mini"><span class="holds"><img src={thumbUrl(p.cover!)} alt="" /></span><span class="pane"><i></i></span></span>
      {/each}
      {#each { length: 3 - shown.length } as _}
        <span class="mini"><span class="pane"><i></i></span></span>
      {/each}
    </span>
    <span class="card slip"><b>{name}</b><span>{count} projects</span></span>
  {/if}
</button>

<style>
  .grp.a .card {
    box-shadow:
      inset 0 0 0 3px #b6924a,
      inset 0 0 0 4px #6f552699,
      0 0 0 1px #0003,
      0 0 0 4px #ffffff40,
      0 2px 5px #0006;
  }
  .grp.b .in {
    background: #7c8794;
  }
  .minis {
    position: absolute;
    inset: 6px 6px 66px;
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
  }
  .mini {
    position: relative;
    border-radius: 5px 5px 9px 9px;
    background: radial-gradient(90% 110% at 50% 0, #fbfcfd, #b9c2cd);
    box-shadow: inset 0 5px 9px #0005;
  }
  .holds {
    position: absolute;
    inset: 8px 5px 20px;
  }
  .holds img {
    width: 100%;
    height: 100%;
    object-fit: contain;
    translate: 0 calc(var(--out, 0) * -10px);
    transition: translate 0.5s var(--spring);
    filter: drop-shadow(0 3px 3px #14233a66);
  }
  .pane {
    position: absolute;
    inset: 0;
    border-radius: 5px 5px 9px 9px;
    background: linear-gradient(#ffffffb0 0 8px, #ffffff3d 9px, #f2f6fa30 60%, #dde4ec70);
    box-shadow:
      inset 0 1px 0 #fffffff2,
      inset 0 9px 0 -8px #7d8896,
      inset 0 0 0 1px #ffffff80,
      0 1px 0 #0000004d,
      0 6px 9px -4px var(--drop);
    transform-origin: 50% 100%;
    transform: translateY(calc(var(--out, 0) * 16px));
    transition: transform 0.5s var(--spring);
  }
  .pane i {
    position: absolute;
    left: 50%;
    bottom: 8px;
    width: 14px;
    height: 14px;
    translate: -50%;
    border-radius: 50%;
    background: radial-gradient(circle at 36% 27%, #fff 0 9%, #d9dee4 24%, #8b939d 55%, #3f464f 84%, #a9b1ba);
    box-shadow: 0 3px 4px #0007;
  }
  .slip {
    display: block;
  }
</style>
