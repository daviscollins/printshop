<script lang="ts">
  // One model file of a project. Opens to show its notes, filament, prints and earlier saves.
  import { untrack } from "svelte";
  import { fileUrl } from "../lib/api";
  import { GUEST } from "../lib/browser";
  import { fold, isFolding } from "../lib/fold";
  import { listed, stem, when } from "../lib/format";
  import { prefs } from "../lib/prefs.svelte";
  import type { Saver } from "../lib/save.svelte";
  import type { ModelFile, Piece } from "../types";
  import Bookmark from "./Bookmark.svelte";
  import { change, openInStudio, opensInStudio, openWithHelper } from "./changes";
  import { FavoriteMark } from "./favorite.svelte";
  import FilamentList from "./FilamentList.svelte";
  import FilePicture from "./FilePicture.svelte";
  import { describePrint, fileName, RATINGS } from "./projects";
  import RestoreButton from "./RestoreButton.svelte";

  interface Props {
    piece: Piece;
    /** All of the project's. */
    pieces: Piece[];
    file: ModelFile;
    saver: Saver;
    open: boolean;
    /** It was clicked open, so show it in 3D too. */
    onpick: () => void;
    ontoggle: (open: boolean) => void;
    /** It has another place in the list, or its piece another name. */
    onmoved: () => void;
  }
  let { piece, pieces, file: f, saver, open, onpick, ontoggle, onmoved }: Props = $props();

  const others = $derived(pieces.filter(p => p !== piece));
  const single = $derived(piece.files.length === 1);
  const lastResult = $derived(f.prints.find(p => p.ended)?.result);
  const inStudio = $derived(!GUEST && opensInStudio(f));
  const credits = $derived(
    listed(f.name, f.by && "made by " + f.by, f.meta.designer && "original design by " + f.meta.designer),
  );
  const shorten = (text: string) => (text.length > 110 ? text.slice(0, 108).trim() + "…" : text);

  const edit = (fields: object) => saver.run(() => change("/api/project/file", { path: f.path, ...fields }), "Saved");
  /** Marks it as the one to print, or takes that off. Its row then has another place in the list, so go there with it. */
  async function mark() {
    const on = !f.current;
    const saved = await saver.run(
      () => change("/api/project/file", { path: f.path, current: on }).then(() => true),
      on ? "Marked to print" : "Mark removed",
    );
    if (saved) onmoved();
  }
  /** Puts it in another piece, or in one of its own. */
  async function move(select: HTMLSelectElement) {
    const to = select.value;
    const body = to === ALONE ? { alone: true } : { join: pieces.find(p => p.front === to)?.files[0].path };
    const moved = await saver.run(
      async () => {
        await change("/api/project/piece", { path: f.path, ...body });
        return true;
      },
      to === ALONE ? "Moved to a new piece" : `Moved to ${pieces.find(p => p.front === to)?.name}`,
    );
    if (moved) onmoved();
    else select.value = piece.front;
  }
  async function rename(input: HTMLInputElement) {
    const name = input.value;
    const body = { path: f.path, name };
    if (!(await saver.run(() => change("/api/project/piece", body).then(() => true), "Renamed")))
      input.value = piece.name;
    else onmoved();
  }
  const favorite = new FavoriteMark(
    () => f.favorite,
    () => ({ path: f.path }),
  );
  async function setFavorite(e: Event & { currentTarget: HTMLInputElement }) {
    const input = e.currentTarget;
    await favorite.toggle();
    input.checked = favorite.shown;
  }

  const ALONE = "";

  let details: HTMLDetailsElement, body: HTMLElement;
  let started = false;
  // `open` isn't an attribute below, since Svelte would then close it before it has folded
  $effect(() => {
    fold(details, body, open, !started || untrack(() => prefs.reduced));
    started = true;
  });
  function onclick(e: Event) {
    e.preventDefault(); // it would open and close in one jump
    if (!open) onpick();
    ontoggle(!open);
  }
  /** The browser's own search can open it too. */
  function onopened() {
    if (details.open && !open && !isFolding(details)) ontoggle(true);
  }
</script>

<details class={["ver", { cur: f.current, unfolded: open }]} data-v={f.path} bind:this={details} ontoggle={onopened}>
  <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
  <summary {onclick}>
    <FilePicture file={f} />
    <div>
      <b>{fileName(f, piece)}</b>{#if f.current}<span class="tagc">Print this one</span>{/if}
      <small>
        {listed(
          when(f.mtime),
          f.settings.layer_height && f.settings.layer_height + " mm layers",
          f.plates > 1 && f.plates + " plates",
        )}
      </small>
      {#if f.note}<small>{shorten(f.note)}</small>{/if}
    </div>
    {#if f.favorite}<Bookmark kind="filled" label />{/if}
    {#if f.result}<span class="stamp {f.result}">{RATINGS[f.result]}</span>{:else if lastResult === "finished"}<span
        class="stamp ok"
      >
        Printed
      </span>{/if}
  </summary>
  <div class="fold" bind:this={body}>
    <div class="vb">
      {#if !GUEST || f.note}
        <label style="margin-top:9px">
          Notes<textarea
            placeholder="What changed, and how it came out"
            value={f.note}
            readonly={GUEST}
            onchange={e => edit({ note: e.currentTarget.value })}></textarea>
        </label>
      {/if}
      <div class="two">
        {#if !GUEST || f.result}
          <label>
            How it printed<select
              value={f.result}
              disabled={GUEST}
              onchange={e => edit({ result: e.currentTarget.value })}
            >
              {#each Object.entries(RATINGS) as [value, name] (value)}<option {value}>{name}</option>{/each}
            </select>
          </label>
        {/if}
        {#if !GUEST && (others.length || !single)}
          <label>
            Piece<select value={piece.front} onchange={e => move(e.currentTarget)}>
              {#each pieces as p (p.front)}<option value={p.front}>{p.name}</option>{/each}
              {#if !single}<option value={ALONE}>New piece</option>{/if}
            </select>
          </label>
        {/if}
        {#if !GUEST && single}
          <label>Name<input value={piece.name} maxlength="80" onchange={e => rename(e.currentTarget)} /></label>
        {/if}
      </div>
      {#if !GUEST}
        <label class="swt">
          <span><b>Favorite</b><small>Keeps it under Favorites, to print again</small></span>
          <input type="checkbox" role="switch" checked={favorite.shown} onchange={setFavorite} />
        </label>
      {/if}
      {#if f.filaments.length}<div>
          <h4>Filament</h4>
          <FilamentList filaments={f.filaments} />
        </div>{/if}
      {#if f.changes}
        <div>
          <h4>Different from {f.changes.than}</h4>
          <ul class="chg">
            {#each f.changes.list as [what, was, is]}<li>
                {what}{#if was}: {is} <i>instead of {was}</i>{/if}
              </li>{/each}
          </ul>
        </div>
      {/if}
      {#if f.prints.length}<div>
          <h4>Prints</h4>
          {#each f.prints as run (run.id)}<div style="font-size:14px">{describePrint(run)}</div>{/each}
        </div>{/if}
      <div class="bts">
        {#if inStudio && prefs.helper}
          <button class="btn" onclick={() => openWithHelper(f)}>Open in Bambu Studio</button>
          <button class="btn quiet" onclick={() => openInStudio(f)}>Open a copy</button>
        {:else if inStudio}<button class="btn" onclick={() => openInStudio(f)}>Open copy in Bambu Studio</button>{/if}
        {#if !f.cloud}<a class={["btn", { quiet: inStudio }]} href={fileUrl(f.path)} download>Download</a>{/if}
        {#if !GUEST && !single}<button class="btn quiet" onclick={mark}>
            {f.current ? "Remove mark" : "Mark to print"}
          </button>{/if}
      </div>
      {#if f.saves.length}
        <div>
          <h4>Earlier saves of this file</h4>
          {#each f.saves as save (save.sha)}
            <div class="sv">
              <span>{when(save.mtime)}</span>
              <a class="lnk" href="/save/{save.sha}/{encodeURIComponent(`${stem(f.name)}.${f.ext}`)}" download>
                Download
              </a>
              <RestoreButton sha={save.sha} path={f.path} {saver}>Bring back as a new file</RestoreButton>
            </div>
          {/each}
        </div>
      {/if}
      <small class="muted" style="overflow-wrap:anywhere">{credits}</small>
    </div>
  </div>
</details>
