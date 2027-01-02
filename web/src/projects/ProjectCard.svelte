<script lang="ts">
  // Everything about one project
  import { onMount, tick, untrack } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import { fileUrl, post } from "../lib/api";
  import { GUEST } from "../lib/browser";
  import { dialog } from "../lib/dialog.svelte";
  import { dropZone } from "../lib/drop";
  import { day, listed, plural } from "../lib/format";
  import { prefs } from "../lib/prefs.svelte";
  import { Saver } from "../lib/save.svelte";
  import { loadProjects, shop } from "../store.svelte";
  import type { Piece } from "../types";
  import Stage from "../viewer/Stage.svelte";
  import CardTop from "./CardTop.svelte";
  import ConvertCard from "./ConvertCard.svelte";
  import { addFiles, change } from "./changes";
  import DrawerModel from "./DrawerModel.svelte";
  import FileRow from "./FileRow.svelte";
  import FilePicture from "./FilePicture.svelte";
  import { lightbox } from "./lightbox.svelte";
  import GroupField, { type Where } from "./GroupField.svelte";
  import { inWords, nameOf, parentOf, partsOf } from "./groups";
  import { followRename, type Kept } from "./open.svelte";
  import Photos from "./Photos.svelte";
  import Place from "./Place.svelte";
  import { findProject, contentsOf, isVideo, modelsOf, STATUSES } from "./projects";
  import RestoreButton from "./RestoreButton.svelte";
  import Wand from "./Wand.svelte";

  interface Props {
    id: string;
    /** The path of a file to open it at. */
    file?: string;
    /** What it had open, if it was here before. */
    kept: Kept;
  }
  let props: Props = $props();
  // The id is the folder's path, so renaming or moving the project changes it
  let id = $state(untrack(() => props.kept.id ?? props.id));
  const project = $derived(findProject(id));

  /** It's hidden with the project that it's inside, whatever its own notes say. */
  const isInSecret = $derived(!!project?.hidden_by && project.hidden_by !== "moved");

  const saver = new Saver();
  let stage = $state<Stage>();
  let column = $state<HTMLElement>();

  /** The paths of the files that are folded open. */
  const open = untrack(() => (props.kept.open ??= new SvelteSet(firstOpen())));
  function firstOpen() {
    if (props.file) return [props.file];
    return project?.pieces.length === 1 ? [project.pieces[0].front] : [];
  }
  onMount(() => {
    if (!props.file) return;
    // The dialog shows right after this is in it, and Safari then scrolls to what has the focus, a frame later
    let frame = requestAnimationFrame(() => {
      frame = requestAnimationFrame(() => column?.querySelector("details[open]")?.scrollIntoView());
    });
    return () => cancelAnimationFrame(frame);
  });

  $effect(() => {
    if (!project) dialog.close(); // its folder is gone
  });

  /** A piece with several files has a section of its own. The ones with a single file share one, as a plain list. */
  const sections = $derived.by(() => {
    const made: Piece[][] = [];
    for (const piece of project?.pieces ?? []) {
      const last = made.at(-1);
      if (piece.files.length === 1 && last?.[0].files.length === 1) last.push(piece);
      else made.push([piece]);
    }
    return made;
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

  /** Gives its folder another name or puts it in another group. Both change what it's known by. */
  const relocate = (fields: { name: string } | Where, message: string) =>
    saver.run(async () => {
      const result = await post<{ id: string }>("/api/project/edit", { project: id, ...fields });
      await loadProjects(() => {
        for (const path of [...open]) {
          open.delete(path);
          open.add(result.id + path.slice(id.length));
        }
        followRename(id, result.id);
        props.kept.id = id = result.id;
      });
      return result;
    }, message);
  async function rename(input: HTMLInputElement) {
    await relocate({ name: input.value }, "Renamed");
    input.value = nameOf(id);
  }
  /** Goes up when a move didn't work, so the choice is what it was again. */
  let tries = $state(0);
  async function move(where: Where) {
    const to = where.new_group ?? where.group;
    const moved = await relocate(where, to ? `Moved to ${inWords(to)}` : "Moved out of its group");
    if (!moved) tries++;
  }
  async function renamePiece(piece: Piece, input: HTMLInputElement) {
    const body = { path: piece.front, name: input.value };
    const renamed = await saver.run(() => change("/api/project/piece", body).then(() => true), "Renamed");
    if (!renamed) input.value = piece.name;
  }
  /** A file that was moved or marked is somewhere else in the list, so go there with it. */
  async function follow(path: string) {
    await tick();
    const row = column?.querySelector<HTMLElement>(`[data-v="${CSS.escape(path)}"]`);
    row?.querySelector("summary")?.focus({ preventScroll: true });
    row?.scrollIntoView({ block: "nearest", behavior: prefs.reduced ? "auto" : "smooth" });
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
      <h2 id="dt" class="sr" tabindex="-1" autofocus>{nameOf(id)}</h2>
      <input
        id="pname"
        value={nameOf(id)}
        aria-label="Project name"
        readonly={GUEST}
        onchange={e => rename(e.currentTarget)}
        onkeydown={e => e.key === "Enter" && e.currentTarget.blur()}
      />
    {/snippet}
    {#snippet picture()}
      <FilePicture file={modelsOf(project).find(f => f.sha === project.cover)} {photo} big onclick={lookAtPhoto} />
    {/snippet}
    {#if parentOf(id)}<Place {id} />{/if}
    <div class="muted">
      {listed(
        contentsOf(project),
        project.mtime && "last changed " + day(project.mtime),
        project.printed && "last printed " + day(project.printed),
      )}
    </div>
    <!-- says what the drawer's label means -->
    {#if project.won}
      <div class="magic muted">
        <Wand />Contains magic filament: its spool was recorded as empty, and the print finished anyway.
      </div>
    {/if}
    {#if project.link}
      <a class="lnk" href={project.link} target="_blank" rel="noreferrer">
        {project.link.startsWith("https://makerworld.com/") ? "View on MakerWorld" : "Where it's from"}
      </a>
    {/if}
  </CardTop>

  <div class="pg">
    <div class="pl">
      {#if project.bad}<p class="fail">{project.bad}</p>{/if}
      <label class="f">
        Status<select value={project.status} disabled={GUEST} onchange={e => edit({ status: e.currentTarget.value })}>
          {#each Object.entries(STATUSES) as [value, name] (value)}<option {value}>{name}</option>{/each}
        </select>
      </label>
      {#if !GUEST && shop.data?.settings.move_projects}
        {#key `${id} ${tries}`}<div class="fields"><GroupField group={parentOf(id)} onchoose={move} /></div>{/key}
      {/if}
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
              {project.bad
                ? "Hidden from guests until the notes above can be read"
                : isInSecret
                  ? `It's in ${nameOf(project.hidden_by!)}, which is secret`
                  : project.hidden_by
                    ? "Hidden because its files came from a secret project"
                    : "Guests can't see this project"}
            </small>
          </span>
          <input
            type="checkbox"
            role="switch"
            checked={project.secret || !!project.bad}
            disabled={!!project.bad || isInSecret}
            onchange={e => setSecret(e.currentTarget)}
          />
        </label>
        <label class="drop" {@attach dropZone(add)}>
          <input type="file" multiple onchange={e => add([...(e.currentTarget.files ?? [])])} /><b>Add files</b><br
          />Choose them or drop them here
        </label>
        {#if partsOf(project).length > 1}
          <button class="btn" onclick={() => dialog.open(ConvertCard, { id }, { over: true, onlyShows: true })}>
            Convert to group
          </button>
        {/if}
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
    </div>

    <div class="pr" bind:this={column}>
      <Stage bind:this={stage} pieces={project.pieces} {open} first={props.file} />
      {#each sections as pieces (pieces[0].files[0].path)}
        {const piece = $derived(pieces[0])}
        <section>
          {#if piece.files.length > 1}
            <h3 class="pn">
              {#if GUEST}{piece.name}{:else}<input
                  value={piece.name}
                  size={piece.name.length}
                  maxlength="80"
                  aria-label="Name of this piece"
                  onchange={e => renamePiece(piece, e.currentTarget)}
                  onkeydown={e => e.key === "Enter" && e.currentTarget.blur()}
                />{/if}<span>{plural(piece.files.length, "file")}</span>
            </h3>
          {/if}
          <div class="vers">
            {#each pieces as piece (piece.files[0].path)}
              {#each piece.files as file (file.path)}
                <FileRow
                  {piece}
                  pieces={project.pieces}
                  {file}
                  {saver}
                  open={open.has(file.path)}
                  onpick={() => stage?.show(file.path)}
                  ontoggle={isOpen => (isOpen ? open.add(file.path) : open.delete(file.path))}
                  onmoved={() => follow(file.path)}
                />
              {/each}
            {/each}
          </div>
        </section>
      {:else}
        <p class="muted">No models yet. Add a 3MF, STL or STEP file.</p>
      {/each}
    </div>
  </div>
{/if}
