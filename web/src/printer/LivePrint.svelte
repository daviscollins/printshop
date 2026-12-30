<script lang="ts">
  // The plate that's being printed, standing at its real height so far
  import { untrack } from "svelte";
  import type { Attachment } from "svelte/attachments";
  import { openPrintingProject } from "../projects/open.svelte";
  import { shop } from "../store.svelte";
  import type { ProjectFile } from "../types";
  import { loadModel, type GpuModel } from "../viewer/models";
  import { plateOf } from "../viewer/plates";
  import { fileLooks } from "../viewer/palette";
  import { cutAt, layersIn, printedLayers } from "../viewer/layers";
  import { ModelView, type Camera } from "../viewer/view";

  let {
    file,
    className,
    camera,
  }: { /** To show another file or plate, use {#key}. */ file: ProjectFile; className: string; camera: Camera } =
    $props();
  let view = $state.raw<ModelView>();
  let model = $state.raw<GpuModel>();
  let ready = $state(false);
  let failed = $state(false);

  // Only what it started with: every refresh brings a new copy of the same file
  const { f, options, job } = untrack(() => ({ f: file, options: camera, job: shop.data?.printer.job }));

  const start: Attachment<HTMLCanvasElement> = canvas => {
    let closed = false;
    let opened: ModelView | undefined;
    (async () => {
      const loaded = await loadModel(f, info => plateOf(job, info.plates));
      const created = await ModelView.create(canvas, { ...options, onDesk: true, onshown: () => (ready = true) });
      if (closed) return created.close();
      opened = created;
      created.show(loaded, fileLooks(f, loaded.info));
      view = created;
      model = loaded;
    })().catch(e => {
      failed = true;
      console.warn("Live print:", e);
    });
    return () => {
      closed = true;
      opened?.close();
    };
  };

  // Cut it off at the layer the printer is on
  $effect(() => {
    const job = shop.data?.printer.job;
    if (!view || !model || !job) return;
    const { size, info } = model;
    const cut = cutAt(
      printedLayers(job, size[2], info.layerHeight).layer,
      layersIn(size[2], info.layerHeight),
      info.layerHeight,
    );
    if (cut === view.cut) return;
    view.cut = cut;
    view.touch();
  });
</script>

<button
  class={[className, ready && "in", failed && "failed"]}
  aria-label="Open the project being printed"
  onclick={openPrintingProject}
>
  <canvas {@attach start}></canvas>
</button>
