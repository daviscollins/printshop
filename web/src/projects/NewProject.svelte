<script lang="ts">
  import { dialog } from "../lib/dialog.svelte";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { Saver } from "../lib/save.svelte";
  import { change } from "./changes";
  import { openProject } from "./open.svelte";

  let { then }: { /** What to do with it, instead of opening it. */ then?: (id: string) => void } = $props();
  const saver = new Saver();
  let name = $state("");

  async function create(e: SubmitEvent) {
    e.preventDefault();
    const project = await saver.run(() => change<{ id: string }>("/api/project/new", { name }));
    if (!project) return;
    if (then) {
      dialog.close();
      then(project.id);
    } else openProject(project.id);
  }
</script>

<div class="dh">
  <div>
    <h2 id="dt">New project</h2>
    <div class="muted">This makes a folder in iCloud Drive, inside 3D Prints.</div>
  </div>
</div>
<form class="imp" onsubmit={create}>
  <!-- svelte-ignore a11y_autofocus -->
  <label class="muted">
    Name<input required maxlength="80" autofocus style="width:100%;margin-top:5px" bind:value={name} />
  </label>
  <ErrorLine {saver} />
  <div class="acts">
    <span class="sp"></span><button type="button" class="btn quiet" onclick={dialog.close}>Cancel</button><button
      class="btn go"
    >
      Create project
    </button>
  </div>
</form>
