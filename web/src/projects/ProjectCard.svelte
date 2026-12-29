<script lang="ts">
  // Everything about one project
  import { onMount, untrack } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import { fileUrl, post } from "../lib/api";
  import { GUEST } from "../lib/browser";
  import { dialog } from "../lib/dialog.svelte";
  import { dropZone } from "../lib/drop";
  import { day, listed, plural } from "../lib/format";
  import { Saver } from "../lib/save.svelte";
  import { loadProjects } from "../store.svelte";
  import Stage from "../viewer/Stage.svelte";
  import CardTop from "./CardTop.svelte";
  import { addFiles, change } from "./changes";
  import DrawerModel from "./DrawerModel.svelte";
  import FilePicture from "./FilePicture.svelte";
  import { lightbox } from "./lightbox.svelte";
  import { followRename } from "./open.svelte";
  import Photos from "./Photos.svelte";
  import { findProject, isVideo, STATUSES, versionsOf } from "./projects";
  import RestoreButton from "./RestoreButton.svelte";
  import VersionRow from "./VersionRow.svelte";

  interface Props {
    id: string;
    /** The path of a file to open it at. */
    version?: string;
  }
  let props: Props = $props();
  // The id is the folder's name, so renaming the project changes it
  let id = $state(untrack(() => props.id));
  const project = $derived(findProject(id));

  const saver = new Saver();
  let stage = $state<Stage>();
  let versions = $state<HTMLElement>();

  /** The paths of the versions that are folded open. */
  const open = new SvelteSet(untrack(firstOpen));
  function firstOpen() {
    if (props.version) return [props.version];
    const current = project?.parts.length === 1 && project.parts[0].versions.find(f => f.current);
    return current ? [current.path] : [];
  }
  onMount(() => {
    if (!props.version) return;
    // The dialog shows right after this is in it, and Safari then scrolls to what has the focus, a frame later
    let frame = requestAnimationFrame(() => {
      frame = requestAnimationFrame(() => versions?.querySelector("details[open]")?.scrollIntoView());
    });
    return () => cancelAnimationFrame(frame);
  });

  $effect(() => {
    if (!project) dialog.close(); // its folder is gone
  });

  const media = $derived([
    ...(project?.files.filter(f => f.kind === "picture") ?? []),
    ...(project?.files.filter(f => f.kind === "file" && isVideo(f.name)) ?? []),
  ]);
  const others = $derived(project?.files.filter(f => f.kind === "file" && !isVideo(f.name)) ?? []);
  const viewable = $derived(media.filter(f => !f.cloud));
  const photo = $derived(project?.photo);
  const lookAtPhoto = $derived(
    photo && viewable.some(f => f.path === photo.path) ? () => lightbox.open(viewable, photo.path) : undefined,
  );

  const edit = (fields: object, message = "Saved") =>
    saver.run(() => change("/api/project/edit", { project: id, ...fields }), message);

  async function rename(input: HTMLInputElement) {
    const renamed = await saver.run(async () => {
      const result = await post<{ id: string }>("/api/project/edit", { project: id, name: input.value });
      await loadProjects(() => {
        for (const path of [...open]) {
          open.delete(path);
          open.add(result.id + path.slice(id.length));
        }
        id = result.id;
        followRename(id);
      });
      return result;
    }, "Renamed");
    input.value = renamed?.id ?? id;
  }
  async function setSecret(input: HTMLInputElement) {
    const saved = await edit(
      { secret: input.checked },
      input.checked ? "Hidden from guests" : "Guests can see this now",
    );
    if (!saved) input.checked = !input.checked;
  }
  const add = (files: File[]) => addFiles(id, files, path => open.add(path));
</script>

{#if project}
  <CardTop favorite={project.favorite} target={{ project: id }} {saver}>
    {#snippet title()}
      <!-- svelte-ignore a11y_autofocus -->
      <h2 id="dt" class="sr" tabindex="-1" autofocus>{id}</h2>
      <input
        id="pname"
        value={id}
        aria-label="Project name"
        readonly={GUEST}
        onchange={e => rename(e.currentTarget)}
        onkeydown={e => e.key === "Enter" && e.currentTarget.blur()}
      />
    {/snippet}
    {#snippet picture()}
      <FilePicture file={versionsOf(project).find(f => f.sha === project.cover)} {photo} big onclick={lookAtPhoto} />
    {/snippet}
    <div class="muted">
      {listed(
        plural(project.count, "file"),
        project.mtime && "last changed " + day(project.mtime),
        project.printed && "last printed " + day(project.printed),
      )}
    </div>
    {#if project.link}
      <a class="lnk" href={project.link} target="_blank" rel="noreferrer">
        {project.link.startsWith("https://makerworld.com/") ? "View on MakerWorld" : "Where it's from"}
      </a>
    {/if}
  </CardTop>
  <datalist id="parts">
    {#each project.parts as part (part.name)}<option value={part.name}></option>{/each}
  </datalist>

  <div class="pg">
    <div class="pl">
      {#if project.bad}<p class="fail">{project.bad}</p>{/if}
      <label class="f">
        Status<select value={project.status} disabled={GUEST} onchange={e => edit({ status: e.currentTarget.value })}>
          {#each Object.entries(STATUSES) as [value, name] (value)}<option {value}>{name}</option>{/each}
        </select>
      </label>
      {#if !GUEST || project.notes}
        <label class="f">
          Project notes<textarea
            id="pnotes"
            placeholder="What it's for, ideas, things to fix"
            value={project.notes}
            readonly={GUEST}
            onchange={e => edit({ notes: e.currentTarget.value })}></textarea>
        </label>
      {/if}
      {#if !GUEST}
        <label class="swt">
          <span>
            <b>Secret</b><small>
              {project.bad ? "Hidden from guests until the notes above can be read" : "Guests can't see this project"}
            </small>
          </span>
          <input
            type="checkbox"
            role="switch"
            checked={project.secret || !!project.bad}
            disabled={!!project.bad}
            onchange={e => setSecret(e.currentTarget)}
          />
        </label>
        <label class="drop" {@attach dropZone(add)}>
          <input type="file" multiple onchange={e => add([...(e.currentTarget.files ?? [])])} /><b>Add files</b><br
          />Choose them or drop them here
        </label>
      {/if}
      {#if media.length}<Photos {project} {media} {saver} />{/if}
      {#if !GUEST}<DrawerModel {project} {saver} />{/if}
      {#if others.length}
        <div>
          <h3>Other files</h3>
          {#each others as f (f.path)}<div class="sv">
              <a class="lnk" href={fileUrl(f.path)} target="_blank">{f.name}</a>
            </div>{/each}
        </div>
      {/if}
      {#if project.removed.length}
        <div>
          <h3>Removed from the folder</h3>
          {#each project.removed as f (f.name)}<div class="sv">
              <span style="overflow-wrap:anywhere">{f.name}</span><RestoreButton
                sha={f.sha}
                path="{id}/{f.name}"
                {saver}
              >
                Put back
              </RestoreButton>
            </div>{/each}
        </div>
      {/if}
      {#if !GUEST}<p class="muted" style="font-size:13px">
          To edit a file and save it back here, open it from iCloud Drive in Finder.
        </p>{/if}
    </div>

    <div class="pr" bind:this={versions}>
      <Stage bind:this={stage} parts={project.parts} cover={project.cover} {open} first={props.version} />
      {#each project.parts as part (part.name)}
        <section>
          <h3>
            {part.name}{#if part.versions.length > 1}<span>{plural(part.versions.length, "version")}</span>{/if}
          </h3>
          <div class="vers">
            {#each part.versions as file (file.path)}
              <VersionRow
                {part}
                {file}
                {saver}
                open={open.has(file.path)}
                onpick={() => stage?.show(file.path)}
                ontoggle={isOpen => (isOpen ? open.add(file.path) : open.delete(file.path))}
              />
            {/each}
          </div>
        </section>
      {:else}
        <p class="muted">No models yet. Add a 3MF, STL or STEP file.</p>
      {/each}
    </div>
  </div>
{/if}
