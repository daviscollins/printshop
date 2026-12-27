<script lang="ts">
  // The printer from the front, with the part it's printing behind the glass
  import { thumbUrl } from "../lib/api";
  import LivePrint from "../printer/LivePrint.svelte";
  import { openPrintingProject } from "../projects/open.svelte";
  import { livePrint, printing } from "../projects/projects";
  import type { Job } from "../types";
  import { canShow3d } from "../viewer/gpu";

  const CAMERA = { pitch: 0.3, yaw: -0.5, fov: 0.3, pad: 0.94 };

  let { job = null, on = false, model = "" }: { job?: Job | null; on?: boolean; model?: string } = $props();
  const p1s = $derived(model === "P1S");
  let chamberWidth = $state(0);
  const file = $derived(job ? printing()?.file : undefined);
  const live = $derived(job ? livePrint() : undefined);
  /** The file's own picture, on devices without 3D. */
  const picture = $derived(file?.thumb && !canShow3d() ? file.sha : null);
  const body = $props.id();
  const chamber = body + "c";
  const pct = $derived(job ? Math.round(job.pct || 0) : 0);
</script>

{#if p1s}
  <svg viewBox="0 0 280 318" aria-hidden="true">
    <defs>
      <linearGradient id={body} x2="0" y2="1">
        <stop stop-color="#4a4d51" /><stop offset=".5" stop-color="#37393d" /><stop offset="1" stop-color="#27292c" />
      </linearGradient>
      <linearGradient id={chamber} x2="0" y2="1">
        <stop stop-color={on ? "#e4ebf2" : "#17191c"} /><stop offset="1" stop-color={on ? "#8f9dab" : "#0c0d0f"} />
      </linearGradient>
    </defs>
    <!-- feet and body, with a rounded post down each side -->
    <rect x="24" y="306" width="44" height="12" rx="4" fill="#111" /><rect
      x="212"
      y="306"
      width="44"
      height="12"
      rx="4"
      fill="#111"
    />
    <rect x="2" y="8" width="276" height="302" rx="12" fill="url(#{body})" />
    <path d="M6 14h16v290H6zM258 14h16v290h-16z" fill="#fff" opacity=".07" />
    <rect
      x="2"
      y="8"
      width="276"
      height="302"
      rx="12"
      fill="none"
      stroke="#fff"
      stroke-opacity=".17"
      stroke-width="1.5"
    />
    <!-- the glass door's opening, lit when the printer is connected -->
    <rect x="24" y="62" width="232" height="226" rx="3" fill="#0b0c0e" /><rect
      x="32"
      y="70"
      width="216"
      height="210"
      rx="2"
      fill="url(#{chamber})"
    />
    <path d="M32 108h216" stroke={on ? "#555c64" : "#26292d"} stroke-width="7" />
    <!-- toolhead, with its round fan -->
    <g class={job && !job.paused && !job.preparing ? "hd" : ""}>
      <rect x="120" y="84" width="40" height="32" rx="4" fill={on ? "#8b9096" : "#3b3e42"} /><path
        d="M122 116h36l-4 11h-28z"
        fill={on ? "#54595f" : "#24272a"}
      />
      <circle cx="138" cy="99" r="10" fill="#15171a" stroke="#c4c9ce" stroke-opacity={on ? 0.8 : 0.3} />
      {#if job}<circle cx="140" cy="132" r="3" fill="#ff9a4a" />{/if}
    </g>
    <!-- bed -->
    <path d="M46 246h188v9H46z" fill={on ? "#b9bec4" : "#34373b"} /><path d="M44 255h192v5H44z" fill="#1f2226" />
    <!-- name -->
    <path d="M192 26h4v15h-4zm6 0h4v5l-4 3zm0 11 4-3v7h-4z" fill="#e8edf2" />
    <g fill="#e8edf2" font-family="system-ui, sans-serif" font-weight="700">
      <text x="207" y="33" font-size="9">Bambu Lab</text><text x="207" y="43" font-size="9">P1S</text>
    </g>
    <!-- the screen and its buttons, standing proud of the top left -->
    <rect x="16" y="4" width="138" height="46" rx="8" fill="#6d7176" stroke="#000" stroke-opacity=".45" />
    <circle cx="125" cy="27" r="15" fill="#8d9298" stroke="#3c4044" /><circle cx="125" cy="27" r="6" fill="#565b60" />
    <circle cx="146" cy="16" r="4" fill="#4a4e53" /><circle cx="145" cy="39" r="4" fill="#4a4e53" />
  </svg>
{:else}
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
{/if}
<div class={["scr", { p1s }]}>
  <b>{job ? pct + "%" : on ? "Ready" : "Off"}</b>{#if job}<i style:--p={pct / 100}></i>{/if}
</div>
<div class="chm" bind:clientWidth={chamberWidth}>
  {#if live && chamberWidth >= 60}{#key live.sha}<LivePrint file={live} className="live3b" camera={CAMERA} />{/key}
  {:else if picture}<button class="live3b in" aria-label="Open the project being printed" onclick={openPrintingProject}>
      <img src={thumbUrl(picture)} alt="" />
    </button>{/if}
</div>
<svg class="gls" viewBox="0 0 280 318" aria-hidden="true">
  {#if p1s}
    <path d="M32 70h216v210H32z" fill="#05080b" opacity={on ? 0.24 : 0.4} />
    <path d="M60 280L136 70h30L90 280z" fill="#fff" opacity=".07" />
    <g fill="#5d6166" stroke="#000" stroke-opacity=".5">
      <circle cx="42" cy="79" r="4.5" /><circle cx="56" cy="79" r="4.5" /><circle cx="42" cy="271" r="4.5" /><circle
        cx="56"
        cy="271"
        r="4.5"
      />
    </g>
    <rect x="220" y="168" width="46" height="13" rx="6.5" fill="#d9dde1" />
    <text x="243" y="177" font-size="7" font-weight="700" text-anchor="middle" fill="#24272a" font-family="system-ui">
      Bambu Lab
    </text>
  {:else}
    <path d="M34 80h212v200H34z" fill="#0c1a26" opacity={on ? 0.13 : 0.3} />
    <path d="M60 280L132 80h40L100 280zM114 280l72-200h14l-72 200z" fill="#fff" opacity=".1" />
    <rect x="240" y="150" width="7" height="50" rx="3.500" fill="#e8edf2" opacity=".85" />
  {/if}
</svg>
