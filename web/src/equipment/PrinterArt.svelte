<script lang="ts">
  // The printer from the front, with the part it's printing behind the glass
  import { thumbUrl } from "../lib/api";
  import { modelOf } from "../lib/models";
  import LivePrint from "../printer/LivePrint.svelte";
  import { openPrintingProject } from "../projects/open.svelte";
  import { livePrint, printing } from "../projects/projects";
  import type { AmsUnit, Job } from "../types";
  import { canShow3d } from "../viewer/gpu";
  import TowerArt from "./TowerArt.svelte";

  const CAMERA = { pitch: 0.3, yaw: -0.5, fov: 0.3, pad: 0.94 };

  interface Props {
    job?: Job | null;
    on?: boolean;
    model?: string;
    /** On one with an AMS of its own: that, and the positions of its rack that have a tool. */
    unit?: AmsUnit | null;
    fitted?: number[];
    /** The one whose tool is on the head. */
    out?: number;
  }
  let { job = null, on = false, model = "", unit = null, fitted = [], out }: Props = $props();
  /** Which drawing, or none of them when it can't be told which printer this is. */
  const art = $derived(modelOf(model)?.art);
  const tower = $derived(art === "h3c" || art === "p3c");
  const docks = $derived(Array.from({ length: modelOf(model)?.tools ?? 0 }, (_, i) => fitted.includes(i + 1)));
  const p1s = $derived(art === "p1s");
  /** An X2D is the P2S's shape in a darker grey, behind darker glass. */
  const dark = $derived(art === "x2d");
  let chamberWidth = $state(0);
  const file = $derived(job ? printing()?.file : undefined);
  const live = $derived(job ? livePrint() : undefined);
  /** The file's own picture, on devices without 3D. */
  const picture = $derived(file?.thumb && !canShow3d() ? file.sha : null);
  const body = $props.id();
  const chamber = body + "c";
  const pct = $derived(job ? Math.round(job.pct || 0) : 0);
</script>

{#if !art}
  <!-- no model's printer: just a box standing where one goes -->
  <svg viewBox="0 0 280 318" aria-hidden="true">
    <rect
      x="6"
      y="10"
      width="268"
      height="298"
      rx="14"
      fill="#8f99a6"
      fill-opacity=".22"
      stroke="#5a677a"
      stroke-width="3"
      stroke-dasharray="10 8"
    />
    <text x="140" y="178" text-anchor="middle" font-size="64" font-weight="700" fill="#5a677a">?</text>
  </svg>
{:else if tower}
  <TowerArt slim={art === "p3c"} {on} printing={!!job && !job.paused && !job.preparing} {unit} {docks} {out} />
{:else if art === "a1"}
  <!-- open at the front and sides: two columns, the rail the head rides, and a bed that comes forward -->
  <svg viewBox="0 0 280 318" aria-hidden="true">
    <defs>
      <linearGradient id={body}>
        <stop stop-color="#878b90" /><stop offset=".35" stop-color="#e3e5e8" /><stop offset="1" stop-color="#9ca0a5" />
      </linearGradient>
      <linearGradient id={chamber} x2="0" y2="1">
        <stop stop-color="#d9dce0" /><stop offset="1" stop-color="#9a9ea3" />
      </linearGradient>
    </defs>
    <!-- the columns and the bar across their tops -->
    <path d="M62 34h22v238H62zM196 34h26v238h-26z" fill="url(#{body})" />
    <path d="M71 62v204M207 62v204" stroke="#34373b" stroke-width="3" />
    <rect x="62" y="34" width="160" height="14" rx="3" fill="url(#{chamber})" />
    <path d="M62 34h24v18H62zM198 34h24v18h-24z" fill="#64686d" />
    <!-- the filament's tube, up from the head and over to the right -->
    <path d="M141 86C141-4 244-8 244 104" fill="none" stroke="#6a727c" stroke-width="3.5" />
    <!-- the rail, its motor on the right and the camera's arm on the left -->
    <rect x="12" y="114" width="232" height="20" rx="3" fill="url(#{chamber})" />
    {#each [30, 48, 66, 84, 102, 174, 192, 210] as cx (cx)}<circle {cx} cy="124" r="2.2" fill="#5d6166" />{/each}
    <rect x="212" y="102" width="56" height="44" rx="5" fill="url(#{chamber})" stroke="#6c7074" />
    <rect x="256" y="112" width="9" height="24" rx="4" fill="#4a4e53" />
    <path d="M18 134v18h30v12H14v-30z" fill="#44474c" />
    <!-- toolhead, with its round window -->
    <g class={job && !job.paused && !job.preparing ? "hd" : ""}>
      <rect x="134" y="66" width="14" height="24" rx="3" fill="#8b9096" />
      <rect x="120" y="86" width="42" height="56" rx="5" fill="url(#{chamber})" stroke="#6c7074" />
      <circle cx="141" cy="110" r="11" fill="#1b1e22" stroke="#b08d24" stroke-width="2.5" />
      <path d="M126 142h30l-5 10h-20z" fill="#3b3e42" />
      <path d="M137 152h8l-4 6z" fill="#b08d24" />
      {#if job}<circle cx="141" cy="162" r="3" fill="#ff9a4a" />{/if}
    </g>
    <!-- base, feet, and the bed riding above it -->
    <rect x="30" y="308" width="40" height="10" rx="4" fill="#111" /><rect
      x="212"
      y="308"
      width="40"
      height="10"
      rx="4"
      fill="#111"
    />
    <rect x="122" y="258" width="38" height="14" fill="#4a4e53" />
    <rect x="42" y="248" width="180" height="12" rx="3" fill={on ? "#3f4449" : "#2d3034"} />
    <path d="M46 249h172" stroke="#fff" stroke-opacity=".25" />
    <rect x="14" y="270" width="252" height="40" rx="10" fill="url(#{chamber})" />
    <path d="M16 298h248" stroke="#2b2e32" stroke-width="3" />
    <rect x="170" y="261" width="78" height="43" rx="6" fill="#24272a" stroke="#d9dde1" stroke-width="2" />
  </svg>
{:else if art === "a1mini"}
  <!-- the A1's little one: a single upright on the right, with the arm and head reaching out from it -->
  <svg viewBox="0 0 280 318" aria-hidden="true">
    <defs>
      <linearGradient id={body}>
        <stop stop-color="#878b90" /><stop offset=".35" stop-color="#e3e5e8" /><stop offset="1" stop-color="#9ca0a5" />
      </linearGradient>
      <linearGradient id={chamber} x2="0" y2="1">
        <stop stop-color="#d9dce0" /><stop offset="1" stop-color="#9a9ea3" />
      </linearGradient>
    </defs>
    <!-- the upright, with its rail -->
    <rect x="178" y="68" width="36" height="204" fill="url(#{body})" />
    <path d="M190 74v196" stroke="#34373b" stroke-width="3" />
    {#each [96, 120, 172, 196, 220, 244] as cy (cy)}<circle cx="190" {cy} r="2.2" fill="#c3c7cb" />{/each}
    <rect x="178" y="62" width="36" height="14" rx="4" fill="#64686d" />
    <!-- the filament's tube, up from the head and over to the end of the arm -->
    <path d="M107 92C107 8 228 6 228 110" fill="none" stroke="#6a727c" stroke-width="3.5" />
    <!-- the arm, its motor on the right and the camera's arm on the left -->
    <rect x="30" y="122" width="160" height="19" rx="3" fill="url(#{chamber})" />
    {#each [46, 62, 78, 142, 158] as cx (cx)}<circle {cx} cy="131.5" r="2.2" fill="#5d6166" />{/each}
    <rect x="176" y="108" width="58" height="44" rx="5" fill="url(#{chamber})" stroke="#6c7074" />
    <rect x="230" y="118" width="8" height="22" rx="4" fill="#4a4e53" />
    <path d="M36 141v18h30v12H32v-30z" fill="#44474c" />
    <!-- toolhead, with its round window -->
    <g class={job && !job.paused && !job.preparing ? "hd" : ""}>
      <rect x="100" y="76" width="14" height="22" rx="3" fill="#8b9096" />
      <rect x="86" y="94" width="42" height="56" rx="5" fill="url(#{chamber})" stroke="#6c7074" />
      <circle cx="107" cy="118" r="11" fill="#1b1e22" stroke="#b08d24" stroke-width="2.5" />
      <path d="M92 150h30l-5 10h-20z" fill="#3b3e42" />
      <path d="M103 160h8l-4 6z" fill="#b08d24" />
      {#if job}<circle cx="107" cy="170" r="3" fill="#ff9a4a" />{/if}
    </g>
    <!-- the small base, its feet, and the bed riding above its left side -->
    <rect x="70" y="308" width="32" height="10" rx="4" fill="#111" /><rect
      x="196"
      y="308"
      width="32"
      height="10"
      rx="4"
      fill="#111"
    />
    <rect x="86" y="258" width="34" height="14" fill="#4a4e53" />
    <rect x="42" y="248" width="124" height="11" rx="3" fill={on ? "#3f4449" : "#2d3034"} />
    <path d="M46 249h116" stroke="#fff" stroke-opacity=".25" />
    <rect x="62" y="270" width="172" height="40" rx="10" fill="url(#{chamber})" />
    <path d="M64 297h96" stroke="#2b2e32" stroke-width="3" />
    <rect x="163" y="272" width="65" height="34" rx="5" fill="#24272a" stroke="#d9dde1" stroke-width="2" />
  </svg>
{:else if p1s}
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
    <!-- the screen and its buttons, standing proud of the top left -->
    <rect x="16" y="4" width="138" height="46" rx="8" fill="#6d7176" stroke="#000" stroke-opacity=".45" />
    <circle cx="125" cy="27" r="15" fill="#8d9298" stroke="#3c4044" /><circle cx="125" cy="27" r="6" fill="#565b60" />
    <circle cx="146" cy="16" r="4" fill="#4a4e53" /><circle cx="145" cy="39" r="4" fill="#4a4e53" />
  </svg>
{:else}
  <svg viewBox="0 0 280 318" aria-hidden="true">
    <defs>
      <linearGradient id={body} x2="0" y2="1">
        <stop stop-color={dark ? "#5f6266" : "#999da1"} /><stop offset=".5" stop-color={dark ? "#4c4f53" : "#85898d"} />
        <stop offset="1" stop-color={dark ? "#3a3c40" : "#6c7074"} />
      </linearGradient>
      <linearGradient id={chamber} x2="0" y2="1">
        <stop stop-color={on ? "#e8eef4" : "#17191c"} /><stop offset="1" stop-color={on ? "#94a2b0" : "#0c0d0f"} />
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
    <rect x="150" y="3" width="22" height="9" rx="2" fill="#c3c7cb" />
    <rect x="2" y="9" width="276" height="301" rx="14" fill="url(#{body})" />
    <path d="M5 16h12v286H5zM263 16h12v286h-12z" fill="#fff" opacity=".1" />
    <rect
      x="2"
      y="9"
      width="276"
      height="301"
      rx="14"
      fill="none"
      stroke="#fff"
      stroke-opacity=".3"
      stroke-width="1.5"
    />
    <!-- the glass door's opening, lit when the printer is connected -->
    <rect x="20" y="55" width="240" height="242" rx="4" fill="#0b0c0e" /><rect
      x="27"
      y="62"
      width="226"
      height="228"
      rx="2"
      fill="url(#{chamber})"
    />
    <path d="M27 108h226" stroke={on ? "#5d656d" : "#26292d"} stroke-width="7" />
    <!-- toolhead, with its big round fan -->
    <g class={job && !job.paused && !job.preparing ? "hd" : ""}>
      <rect x="114" y="74" width="52" height="46" rx="4" fill={on ? "#7d8288" : "#383b3f"} /><path
        d="M122 120h36l-5 9h-26z"
        fill={on ? "#4b5056" : "#232629"}
      />
      <circle
        cx="135"
        cy="96"
        r="16"
        fill="#15171a"
        stroke="#c4c9ce"
        stroke-opacity={on ? 0.8 : 0.3}
        stroke-width="2"
      />
      <circle cx="135" cy="96" r="6" fill="#2b2f33" />
      {#if job}<circle cx="140" cy="134" r="3" fill="#ff9a4a" />{/if}
    </g>
    <!-- bed -->
    <path d="M40 246h200v9H40z" fill={on ? "#3f4449" : "#2d3034"} /><path d="M38 255h204v5H38z" fill="#1f2226" />
    <!-- the touchscreen, standing proud of the top left -->
    <rect x="12" y="1" width="120" height="52" rx="8" fill="#24272a" stroke="#c9cdd1" stroke-width="1.5" />
  </svg>
{/if}
{#if art}
  <div class={["scr", { h3c: art === "h3c", p3c: art === "p3c", p1s, a1: art === "a1", a1mini: art === "a1mini" }]}>
    <b>{job ? pct + "%" : on ? "Ready" : "Off"}</b>{#if job}<i style:--p={pct / 100}></i>{/if}
  </div>
  <div
    class={["chm", { h3c: art === "h3c", p3c: art === "p3c", a1: art === "a1", a1mini: art === "a1mini" }]}
    bind:clientWidth={chamberWidth}
  >
    {#if live && chamberWidth >= 60}{#key live.key}<LivePrint
          file={live.file}
          className="live3b"
          camera={CAMERA}
        />{/key}
    {:else if picture}<button
        class="live3b in"
        aria-label="Open the project being printed"
        onclick={openPrintingProject}
      >
        <img src={thumbUrl(picture)} alt="" />
      </button>{/if}
  </div>
  {#if tower}
    {const top = $derived(art === "p3c" ? 313 : 267)}
    {const bottom = $derived(art === "p3c" ? 603 : 538)}
    <svg class="gls" viewBox="0 0 280 {art === 'p3c' ? 636 : 571}" aria-hidden="true">
      <path d="M27 {top}h226V{bottom}H27z" fill="#05080b" opacity={on ? 0.3 : 0.45} />
      <path d="M64 {bottom}L144 {top}h32L96 {bottom}z" fill="#fff" opacity=".07" />
      <g fill="#5d6166" stroke="#000" stroke-opacity=".5">
        {#each [top + 9, bottom - 9] as cy}<circle cx="36" {cy} r="4.5" />{/each}
      </g>
      <rect x="244" y={(top + bottom) / 2 - 28} width="12" height="56" rx="6" fill="#d9dde1" />
    </svg>
  {:else if art !== "a1" && art !== "a1mini"}
    <svg class="gls" viewBox="0 0 280 318" aria-hidden="true">
      <path
        d={p1s ? "M32 70h216v210H32z" : "M27 62h226v228H27z"}
        fill="#05080b"
        opacity={dark ? (on ? 0.38 : 0.55) : on ? 0.24 : 0.4}
      />
      <path d="M60 280L136 70h30L90 280z" fill="#fff" opacity=".07" />
      <g fill="#5d6166" stroke="#000" stroke-opacity=".5" transform={p1s ? undefined : "translate(-6 -8)"}>
        <circle cx="42" cy="79" r="4.5" /><circle cx="56" cy="79" r="4.5" /><circle
          cx="42"
          cy={p1s ? 271 : 290}
          r="4.5"
        />
        <circle cx="56" cy={p1s ? 271 : 290} r="4.5" />
      </g>
      <rect x="220" y="168" width="46" height="13" rx="6.5" fill="#d9dde1" />
    </svg>
  {/if}
{/if}
