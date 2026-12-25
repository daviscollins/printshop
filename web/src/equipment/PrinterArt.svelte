<script lang="ts">
  // The printer from the front, with the part it's printing behind the glass
  import { thumbUrl } from "../lib/api";
  import LivePrint from "../printer/LivePrint.svelte";
  import { openPrintingProject } from "../projects/open.svelte";
  import { livePrint, printing } from "../projects/projects";
  import type { Job } from "../types";
  import { canShow3d } from "../viewer/gpu";

  const CAMERA = { pitch: 0.3, yaw: -0.5, fov: 0.3, pad: 0.94 };

  let { job = null, on = false }: { job?: Job | null; on?: boolean } = $props();
  let chamberWidth = $state(0);
  const file = $derived(job ? printing()?.file : undefined);
  const live = $derived(job ? livePrint() : undefined);
  /** The file's own picture, on devices without 3D. */
  const picture = $derived(file?.thumb && !canShow3d() ? file.sha : null);
  const body = $props.id();
  const chamber = body + "c";
  const pct = $derived(job ? Math.round(job.pct || 0) : 0);
</script>

<svg viewBox="0 0 280 318" aria-hidden="true">
  <defs>
    <linearGradient id={body} x2="0" y2="1">
      <stop stop-color="#59616b" /><stop offset=".5" stop-color="#3b424a" /><stop offset="1" stop-color="#2a2f36" />
    </linearGradient>
    <linearGradient id={chamber} x2="0" y2="1">
      <stop stop-color={on ? "#f1f7fd" : "#1b2026"} /><stop offset="1" stop-color={on ? "#a5b6c6" : "#0e1114"} />
    </linearGradient>
  </defs>
  <!-- feet and body -->
  <rect x="24" y="306" width="44" height="12" rx="4" fill="#111" /><rect
    x="212"
    y="306"
    width="44"
    height="12"
    rx="4"
    fill="#111"
  />
  <rect x="2" y="4" width="276" height="306" rx="16" fill="url(#{body})" />
  <rect
    x="2"
    y="4"
    width="276"
    height="306"
    rx="16"
    fill="none"
    stroke="#fff"
    stroke-opacity=".17"
    stroke-width="1.500"
  />
  <!-- chamber, lit when the printer is connected -->
  <rect x="26" y="72" width="228" height="216" rx="10" fill="#0b0e11" /><rect
    x="34"
    y="80"
    width="212"
    height="200"
    rx="5"
    fill="url(#{chamber})"
  />
  {#if on}<path d="M34 80h212l-26 20H60z" fill="#fff" opacity=".7" /><path
      d="M60 100h160v132H60z"
      fill="#8fa1b3"
      opacity=".28"
    />{/if}
  <path d="M34 108h212" stroke={on ? "#67737f" : "#2d343b"} stroke-width="5" />
  <!-- toolhead, which moves while printing -->
  <g class={job && !job.paused && !job.preparing ? "hd" : ""}>
    <rect x="118" y="92" width="44" height="34" rx="5" fill={on ? "#38414b" : "#1d2329"} /><path
      d="M133 126h14l-4 9h-6z"
      fill="#c8923c"
    />
    {#if job}<circle cx="140" cy="136" r="3" fill="#ff9a4a" />{/if}
  </g>
  <!-- bed -->
  <path d="M52 246h176l8 9H44z" fill={on ? "#c39a4d" : "#3a3328"} /><path d="M44 255h192v5H44z" fill="#2b3037" />
</svg>
<div class="scr">
  <b>{job ? pct + "%" : on ? "Ready" : "Off"}</b>{#if job}<i style:--p={pct / 100}></i>{/if}
</div>
<div class="chm" bind:clientWidth={chamberWidth}>
  {#if live && chamberWidth >= 60}{#key live.sha}<LivePrint file={live} className="live3b" camera={CAMERA} />{/key}
  {:else if picture}<button class="live3b in" aria-label="Open the project being printed" onclick={openPrintingProject}>
      <img src={thumbUrl(picture)} alt="" />
    </button>{/if}
</div>
<svg class="gls" viewBox="0 0 280 318" aria-hidden="true">
  <path d="M34 80h212v200H34z" fill="#0c1a26" opacity={on ? 0.13 : 0.3} />
  <path d="M60 280L132 80h40L100 280zM114 280l72-200h14l-72 200z" fill="#fff" opacity=".1" />
  <rect x="240" y="150" width="7" height="50" rx="3.500" fill="#e8edf2" opacity=".85" />
</svg>
