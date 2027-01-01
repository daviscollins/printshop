<script lang="ts" module>
  /** Where a project goes, as the server wants it: a group that's there, and perhaps a new one to make in it. */
  export interface Where {
    group: string;
    new_group?: string;
  }
</script>

<script lang="ts">
  // Chooses the group for a project: none, one that's there, or a new one
  import { shop } from "../store.svelte";
  import { groupsOf, inWords } from "./groups";

  interface Props {
    /** The group it's in now, or starts in. */
    group: string;
    /** Told once there's an answer. A new group counts when its name was typed. */
    onchoose: (where: Where) => void;
  }
  let { group, onchoose }: Props = $props();
  // No folder's name has a slash in it, so this can't be one
  const NEW = "/";
  const groups = $derived(groupsOf((shop.projects?.projects ?? []).map(p => p.id)));
  let chosen = $derived(group);
  let name = $state("");
  const isNew = $derived(chosen.startsWith(NEW));

  function choose(to: string) {
    chosen = to;
    name = "";
    if (!to.startsWith(NEW)) onchoose({ group: to });
  }
</script>

<label>
  Group<select value={chosen} onchange={e => choose(e.currentTarget.value)}>
    <option value="">None</option>
    {#each groups as g (g)}<option value={g}>{inWords(g)}</option>{/each}
    <option value={NEW}>New group</option>
    {#if group}<option value={NEW + group}>New group in {inWords(group)}</option>{/if}
  </select>
</label>
{#if isNew}
  <label>
    <!-- svelte-ignore a11y_autofocus -->
    Name of the new group<input
      required
      maxlength="80"
      autofocus
      bind:value={name}
      onchange={() => name.trim() && onchoose({ group: chosen.slice(NEW.length), new_group: name.trim() })}
    />
  </label>
{/if}
