<script lang="ts">
  // A picture of a file on a square of cutting mat
  import { thumbUrl } from "../lib/api";
  import type { ProjectFile, Shot } from "../types";
  import { shotUrl } from "./projects";

  interface Props {
    file?: Pick<ProjectFile, "thumb" | "sha" | "cloud">;
    /** A photo, shown instead of the file's own picture. */
    photo?: Shot | null;
    big?: boolean;
    /** Opens the photo. */
    onclick?: () => void;
  }
  let { file, photo, big = false, onclick }: Props = $props();
</script>

{#if photo && onclick}
  <button class="mat pho zoom" aria-label="Look at the main picture" {onclick}>
    <img src={shotUrl(photo)} alt="" />
  </button>
{:else if photo}
  <span class="mat pho"><img src={shotUrl(photo)} alt="" /></span>
{:else}
  <span class="mat">
    {#if file?.thumb && file.sha}<img src={thumbUrl(file.sha)} alt="" loading="lazy" />{:else if file?.cloud}In iCloud{:else}No{#if big}{" "}{:else}<br
        />{/if}preview{/if}
  </span>
{/if}
