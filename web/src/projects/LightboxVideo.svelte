<script lang="ts">
  import { untrack } from "svelte";
  import type { Attachment } from "svelte/attachments";
  import { fileUrl } from "../lib/api";
  import { GUEST } from "../lib/browser";
  import type { ProjectFile } from "../types";
  import { keepSmallCopy, stillOf } from "./previews";
  import { shotUrl } from "./projects";

  let { file, onsize }: { file: ProjectFile; onsize: (width: number, height: number) => void } = $props();
  // As it was when it was opened: a refresh shouldn't start the video over
  const f = untrack(() => file);
  const poster = f.shot?.small ? shotUrl(f.shot) : undefined;
  let failed = $state(false);
  let needsStill = !poster && !!f.shot && !GUEST;

  const player: Attachment<HTMLVideoElement> = video => {
    video.play().catch(() => {}); // the browser may want a click first
    return () => {
      video.pause();
      video.removeAttribute("src");
      video.load(); // stops the download
    };
  };

  function ontimeupdate({ currentTarget: video }: Event & { currentTarget: HTMLVideoElement }) {
    if (!needsStill || video.currentTime < 0.3 || !video.videoWidth) return;
    needsStill = false;
    keepSmallCopy(f, stillOf(video));
  }
</script>

{#if failed}
  <p>This video won't play in this browser. Download it to watch it.</p>
{:else}
  <!-- svelte-ignore a11y_media_has_caption -->
  <video
    src={fileUrl(f.path)}
    {poster}
    controls
    playsinline
    preload="auto"
    {ontimeupdate}
    onloadedmetadata={e => onsize(e.currentTarget.videoWidth, e.currentTarget.videoHeight)}
    onerror={() => (failed = true)}
    {@attach player}
  ></video>
{/if}
