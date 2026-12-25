<script lang="ts">
  // One model file of a project. Opens to show its notes, filament, prints and earlier saves.
  import { fileUrl } from "../lib/api";
  import { GUEST } from "../lib/browser";
  import { listed, stem, when } from "../lib/format";
  import type { Saver } from "../lib/save.svelte";
  import type { Project, ProjectPart, Version } from "../types";
  import { change, openInStudio, opensInStudio } from "./changes";
  import FavoriteButton from "./FavoriteButton.svelte";
  import FilamentList from "./FilamentList.svelte";
  import FilePicture from "./FilePicture.svelte";
  import { describePrint, RATINGS, versionName } from "./projects";
  import RestoreButton from "./RestoreButton.svelte";
  import Ribbon from "./Ribbon.svelte";

  interface Props {
    project: Project;
    part: ProjectPart;
    file: Version;
    saver: Saver;
    open: boolean;
    /** It was clicked open, so show it in 3D too. */
    onpick: () => void;
    ontoggle: (open: boolean) => void;
  }
  let { project, part, file: f, saver, open, onpick, ontoggle }: Props = $props();

  const current = $derived(f.current && part.versions.length > 1);
  const lastResult = $derived(f.prints.find(p => p.ended)?.result);
  const inDrawer = $derived(f.sha === project.cover);
  const credits = $derived(
    listed(f.name, f.by && "made by " + f.by, f.meta.designer && "original design by " + f.meta.designer),
  );
  const shorten = (text: string) => (text.length > 110 ? text.slice(0, 108).trim() + "…" : text);

  const edit = (fields: object) => saver.run(() => change("/api/project/file", { path: f.path, ...fields }), "Saved");
  const makeCurrent = () =>
    saver.run(
      () => change("/api/project/file", { path: f.path, current: true, siblings: part.versions.map(v => v.name) }),
      "Now the current version",
    );
  const toggleDrawer = () =>
    f.drawer
      ? saver.run(() => change("/api/project/drawer", { path: f.path, on: false }), "printshop picks the model again")
      : saver.run(() => change("/api/project/drawer", { path: f.path }), "It's in the drawer now");
</script>

<details class={["ver", { cur: current }]} data-v={f.path} {open} ontoggle={e => ontoggle(e.currentTarget.open)}>
  <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
  <summary onclick={() => open || onpick()}>
    <FilePicture file={f} />
    <div>
      <b>{versionName(f, part)}</b>{#if current}<span class="tagc">Current</span>{/if}
      <small>
        {listed(
          when(f.mtime),
          f.settings.layer_height && f.settings.layer_height + " mm layers",
          f.plates > 1 && f.plates + " plates",
        )}
      </small>
      {#if f.note}<small>{shorten(f.note)}</small>{/if}
    </div>
    {#if f.favorite}<Ribbon />{/if}
    {#if f.result}<span class="stamp {f.result}">{RATINGS[f.result]}</span>{:else if lastResult === "finished"}<span
        class="stamp ok"
      >
        Printed
      </span>{/if}
  </summary>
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
      <label>
        Part<input
          value={part.name}
          list="parts"
          readonly={GUEST}
          onchange={e => edit({ part: e.currentTarget.value })}
        />
      </label>
    </div>
    {#if f.filaments.length}<div>
        <h4>Filament</h4>
        <FilamentList filaments={f.filaments} />
      </div>{/if}
    {#if f.changes.length}
      <div>
        <h4>Changed since the version before</h4>
        <ul class="chg">
          {#each f.changes as [what, was, is]}<li>
              {what}{#if was}: {is} <i>was {was}</i>{:else}{" "}{is}{/if}
            </li>{/each}
        </ul>
      </div>
    {/if}
    {#if f.prints.length}<div>
        <h4>Prints</h4>
        {#each f.prints as run (run.id)}<div style="font-size:14px">{describePrint(run)}</div>{/each}
      </div>{/if}
    <div class="bts">
      {#if !GUEST && opensInStudio(f)}<button class="btn" onclick={() => openInStudio(f)}>
          Open copy in Bambu Studio
        </button>{/if}
      {#if !f.cloud}<a class="btn" href={fileUrl(f.path)} download>Download</a>{/if}
      {#if !GUEST}
        {#if part.versions.length > 1 && !f.current}<button class="btn" onclick={makeCurrent}>Make current</button>{/if}
        <FavoriteButton labeled on={f.favorite} target={{ path: f.path }} />
        {#if f.thumb}<button class="btn dbtn" aria-pressed={inDrawer} onclick={toggleDrawer}>
            {inDrawer ? "In the drawer" : "Show in drawer"}
          </button>{/if}
      {/if}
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
</details>
