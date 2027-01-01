<script lang="ts">
  import { untrack } from "svelte";
  import { dialog } from "../lib/dialog.svelte";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { Saver } from "../lib/save.svelte";
  import { change } from "./changes";
  import GroupField, { type Where } from "./GroupField.svelte";
  import { openProject } from "./open.svelte";

  interface Props {
    /** The group it starts in. */
    group?: string;
    /** What to do with it, instead of opening it. */
    then?: (id: string) => void;
  }
  let { group = "", then }: Props = $props();
  const saver = new Saver();
  let name = $state("");
  let where = $state.raw<Where>({ group: untrack(() => group) });

  async function create(e: SubmitEvent) {
    e.preventDefault();
    const project = await saver.run(() => change<{ id: string }>("/api/project/new", { name, ...where }));
    if (!project) return;
    if (then) {
      dialog.close();
      then(project.id);
    } else openProject(project.id);
  }
</script>

<div class="dh">
  <div>
    <h2 id="dt" tabindex="-1">New project</h2>
    <div class="muted">This makes a folder in iCloud Drive, inside 3D Prints.</div>
  </div>
</div>
<form class="imp fields" onsubmit={create}>
  <!-- svelte-ignore a11y_autofocus -->
  <label>Name<input required maxlength="80" autofocus bind:value={name} /></label>
  <GroupField {group} onchoose={to => (where = to)} />
  <ErrorLine {saver} />
  <div class="acts">
    <span class="sp"></span><button type="button" class="btn quiet" onclick={dialog.close}>Cancel</button><button
      class="btn go"
    >
      Create project
    </button>
  </div>
</form>
