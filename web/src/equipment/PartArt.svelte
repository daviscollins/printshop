<script lang="ts" module>
  import type { Part } from "../types";

  export type PartLook = Pick<Part, "kind" | "name"> &
    Partial<Pick<Part, "detail" | "size" | "material" | "surface" | "for_thick">>;
  type Drawing = "plate" | "nozzle" | "ams" | "lite" | "printer" | "tube" | "bottle" | "tool" | "bag" | "box" | "rack";

  /** The outlines. They're all that shows when the thing itself isn't on the board. */
  const OUTLINE: Record<Exclude<Drawing, "ams">, string> = {
    plate: "M16 22q0-6 6-6h76q6 0 6 6v74q0 6-6 6H79l-4 8H45l-4-8H22q-6 0-6-6z",
    nozzle: "M43 14h34v16h6v42H67v8h13v18H70l-6 13h-8l-6-13H40V80h13v-8H37V30h6z",
    // an AMS lite's stand: a pair of spools to a side of its arm, on a foot
    lite: "M52 14h16v18c4-6 11-9 18-7c12 2 18 14 15 24c10 6 13 20 6 30c-7 11-21 13-31 7c-2 6-2 8 0 10h14q6 0 6 6v4H24v-4q0-6 6-6h14c2-2 2-4 0-10c-10 6-24 4-31-7c-7-10-4-24 6-30c-3-10 3-22 15-24c7-2 14 1 18 7z",
    printer: "M20 14h80q6 0 6 6v80q0 6-6 6H20q-6 0-6-6V20q0-6 6-6z",
    tube: "M60 16a44 44 0 1 1 0 88a44 44 0 1 1 0-88zM60 38a22 22 0 1 0 0 44a22 22 0 1 0 0-44z",
    bottle: "M52 14h16v14l10 12v60q0 8-8 8H50q-8 0-8-8V40l10-12z",
    tool: "M52 14h16q5 0 5 5v40l13 8v34q0 4-4 4H38q-4 0-4-4V67l13-8V19q0-5 5-5z",
    // a tool from a changer's rack: its fan, the hotend under it, and the nozzle
    rack: "M38 14h44q7 0 7 7v44q0 7-7 7h-2v17H68l-6 15h-4l-6-15H40V72h-2q-7 0-7-7V21q0-7 7-7z",
    bag: "M30 18h60q4 0 4 4l-3 80q0 5-5 5H34q-5 0-5-5l-3-80q0-4 4-4z",
    box: "M20 38l40-18 40 18v48L60 106 20 86z",
  };

  const TIPS: Record<string, string> = {
    "Hardened steel": "#59626e",
    "Stainless steel": "#d3dae2",
    Brass: "#dba93f",
    "Tungsten carbide": "#30363f",
    Diamond: "#a9ecf5",
    Ruby: "#d3264b",
  };
  const RAINBOW = ["#7fe0df", "#9aa8f5", "#d79bea", "#ff9fc0", "#ffd98a", "#8fe6b0"];

  function drawingOf(kind: Part["kind"], words: string): Drawing {
    if (kind === "plate" || kind === "nozzle") return kind;
    if (kind === "tool") return "rack";
    if (kind === "gear") return /\bams lite\b/.test(words) ? "lite" : /\bams\b/.test(words) ? "ams" : "printer";
    if (/ptfe|tube|belt|cable/.test(words)) return "tube";
    if (/oil|grease|glue|bottle/.test(words)) return "bottle";
    if (/scraper|cutter|unclog|\btool/.test(words)) return "tool";
    return kind === "care" ? "bag" : "box";
  }

  // Something on the wishlist is an outline of magic: a glow, stars that catch the light, and dust floating off
  const STAR = "M0-10Q.5-.5 10 0Q.5.5 0 10Q-.5.5-10 0Q-.5-.5 0-10z";
  const MAGIC = ["#ffb300", "#ff4fa3", "#8b5cff", "#19b5ff"];
  const SPACING = 10.5;
  const FLARE_EVERY = 4;

  /** The same scatter every time, from 0 to 1. */
  const scatter = (i: number, salt: number) => Math.abs(Math.sin(i * 12.9898 + salt * 78.233) * 43758.5453) % 1;

  /** Stars along an outline. Every few there's a big one, and those flash one after the other, all the way round. */
  function starsOn(outline: string) {
    const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
    path.setAttribute("d", outline);
    const length = path.getTotalLength();
    const count = Math.round(length / SPACING / FLARE_EVERY) * FLARE_EVERY;
    return Array.from({ length: count }, (_, i) => {
      const { x, y } = path.getPointAtLength((i / count) * length);
      const flare = i % FLARE_EVERY === 0;
      const stray = flare ? 0 : 5;
      return {
        x: x + (scatter(i, 1) - 0.5) * stray,
        y: y + (scatter(i, 2) - 0.5) * stray,
        flare,
        size: flare ? 1.15 + scatter(i, 3) * 0.35 : 0.5 + scatter(i, 3) * 0.4,
        color: Math.floor(scatter(i, 4) * MAGIC.length),
        delay: flare ? (i / count - 1) * 4 : -scatter(i, 5) * 3,
      };
    });
  }

  /** The first color whose words are in the name. */
  const pick = <T,>(words: string, choices: [RegExp, T][], otherwise: T) =>
    choices.find(([pattern]) => pattern.test(words))?.[1] ?? otherwise;
</script>

<script lang="ts">
  // A drawing of an accessory, going by its kind and what its name says
  import { shop } from "../store.svelte";

  let { part: p, wish = false }: { part: PartLook; wish?: boolean } = $props();
  const id = $props.id();
  const body = `url(#${id})`;
  const holo = id + "holo";

  const words = $derived(`${p.name} ${p.detail ?? ""}`.toLowerCase());
  const drawing = $derived(drawingOf(p.kind, words));

  const small = $derived(/\bht\b/.test(words)); // an AMS HT, for one spool
  const ams = $derived(small ? { x: 30, width: 60 } : { x: 8, width: 104 });
  const outline = $derived(
    drawing === "ams"
      ? `M${ams.x} 42q0-24 24-24h${ams.width - 48}q24 0 24 24v52q0 8-8 8H${ams.x + 8}q-8 0-8-8z`
      : OUTLINE[drawing],
  );
  const stars = $derived(wish ? starsOn(outline) : []);
  const loaded = $derived(
    (shop.data?.printer.units ?? []).flatMap(u => u.slots).flatMap(s => (s.loaded && s.hex.length ? [s.hex[0]] : [])),
  );
  const rolls = $derived(
    ["#e8edf2", "#4aa3c7", "#e5894a", "#6fb488"]
      .map((color, i) => (small ? color : (loaded[i] ?? color)))
      .slice(0, small ? 1 : 4),
  );

  const plate = $derived(
    pick(
      words,
      [
        [/tack|cool/, ["#3f6474", "#22404e"]],
        [/glacier/, ["#cfe0ea", "#9db8c8"]],
        [/engineer|high temp/, ["#5a626d", "#373d46"]],
        [/pei/, ["#c9993f", "#94702e"]],
      ],
      p.surface ? ["#c9993f", "#94702e"] : ["#7d8896", "#535d6a"],
    ),
  );
  const dual = $derived(/\bdual\b/.test(words)); // drawn half and half: textured, then smooth
  const textured = $derived(dual || (p.surface ? p.surface === "textured" : /glacier/.test(words)));
  const tip = $derived(TIPS[p.material ?? ""] ?? "#8f99a5");
  /** One that cuts or draws has no hotend. */
  const prints = $derived(!/\b(cut|draw)/.test(words));
  const label = $derived(
    drawing === "bottle"
      ? pick(
          words,
          [
            [/grease/, "#d8672b"],
            [/glue/, "#6a5fc4"],
          ],
          "#1f8a94",
        )
      : pick(
          words,
          [
            [/desiccant|sieve/, "#2d7fb8"],
            [/sock/, "#c94b3b"],
            [/wip|sponge|clean/, "#4f9d69"],
          ],
          "#5b6b80",
        ),
  );
</script>

{#snippet shade(from: string, to: string, across = false)}
  <defs>
    <linearGradient {id} x2={across ? 1 : 0.35} y2={across ? 0 : 1}>
      <stop stop-color={from} /><stop offset="1" stop-color={to} />
    </linearGradient>
  </defs>
{/snippet}

<svg class={["pic3", wish && "wish"]} viewBox="0 0 120 120" aria-hidden="true">
  <path class="sil" fill-rule={drawing === "tube" ? "evenodd" : undefined} d={outline} />
  {#if wish}
    <defs>
      <linearGradient {id} x2="1" y2="1">
        {#each MAGIC as color, i}<stop offset={i / 3} stop-color={color} />{/each}
      </linearGradient>
      {#each MAGIC as color, i}
        <radialGradient id="{id}glow{i}">
          <stop stop-color="#fff" /><stop offset=".22" stop-color={color} stop-opacity=".75" />
          <stop offset="1" stop-color={color} stop-opacity="0" />
        </radialGradient>
      {/each}
    </defs>
    {#each [17, 11, 6] as width}<path
        d={outline}
        fill="none"
        stroke={body}
        stroke-width={width}
        stroke-opacity=".09"
        stroke-linejoin="round"
      />{/each}
    {#each stars as { x, y, flare, size, color, delay }, i}
      {#if i % 3 === 1}<circle
          class="dust"
          cx={x}
          cy={y}
          r="1.3"
          fill={MAGIC[color]}
          style:animation-delay="{delay * 1.6}s"
        />{/if}
      <g transform="translate({x} {y}) scale({size})">
        <g class={["star", flare && "flare"]} style:animation-delay="{delay}s">
          <circle r="9" fill="url(#{id}glow{color})" />
          <path d={STAR} fill={MAGIC[color]} />
          <path d={STAR} fill="#fff" transform="scale(.64)" />
        </g>
      </g>
    {/each}
  {:else if drawing === "plate"}
    {@render shade(plate[0], plate[1])}
    <path d={outline} fill={body} />
    {#if p.surface === "holographic"}
      <defs>
        <linearGradient id={holo} x2="1" y2="1">
          {#each RAINBOW as color, i}<stop offset={i / 5} stop-color={color} />{/each}
        </linearGradient>
      </defs>
      <path d={outline} fill="url(#{holo})" opacity=".88" />
      {#each [0, 1, 2, 3, 4, 5] as i}<path
          d="M{22 + i * 15} 102L{34 + i * 15} 18"
          stroke="#fff"
          stroke-opacity={i % 2 ? 0.34 : 0.16}
          stroke-width={i % 2 ? 2 : 6}
        />{/each}
    {:else if textured}
      {#each { length: 70 } as _, i}<circle
          cx={20 + ((i * 37.7) % 80)}
          cy={24 + ((i * 23.3) % 74)}
          r=".9"
          fill={i % 3 ? "#fff" : "#000"}
          opacity={i % 3 ? 0.3 : 0.22}
        />{/each}
    {:else}
      <path d="M22 96L98 20" stroke="#fff" stroke-opacity=".13" stroke-width="17" />
    {/if}
    {#if dual}
      <defs>
        <linearGradient id="{id}smooth" x2=".35" y2="1">
          <stop stop-color="#5a626d" /><stop offset="1" stop-color="#373d46" />
        </linearGradient>
        <clipPath id="{id}half"><path d="M74 0H120V120H46z" /></clipPath>
      </defs>
      <g clip-path="url(#{id}half)">
        <path d={outline} fill="url(#{id}smooth)" />
        <path d="M66.6 102L104 64.6V43.4L45.4 102z" fill="#fff" fill-opacity=".13" />
      </g>
      <path d="M70.3 16L48.8 108" stroke="#fff" stroke-opacity=".6" stroke-width="1.5" />
    {/if}
    <path d={outline} fill="none" stroke="#fff" stroke-opacity=".28" stroke-width="1.5" /><circle
      cx="60"
      cy="24"
      r="4"
      fill="#0006"
    />
  {:else if drawing === "nozzle"}
    {@render shade("#eef1f4", "#8c96a2", true)}
    <path d="M43 14h34v17H43z" fill="#3a434e" /><path d="M37 30h46v42H37z" fill={body} />
    {#each [36, 43, 50, 57, 64] as y}<path d="M37 {y}h46" stroke="#4d5763" stroke-width="2.4" />{/each}
    <path d="M53 72h14v9H53z" fill="#aab2bc" /><path
      d="M40 80h40v18H40z"
      fill={/high[- ]flow/.test(words) ? "#d8672b" : "#2f3742"}
    />
    <path d="M50 98h20l-6 13h-8z" fill={tip} /><path d="M40 95h40v4H40z" fill={tip} />
    {#if p.size}<text
        x="60"
        y="93"
        text-anchor="middle"
        font-size="13.5"
        font-weight="700"
        fill="#fff"
        font-family="var(--din)"
      >
        {p.size}
      </text>{/if}
    <circle cx="60" cy="22" r="4" fill="#0007" />
  {:else if drawing === "ams"}
    {@render shade("#5a6470", "#2a313a")}
    <path d={outline} fill={body} /><path
      d="M{ams.x + 8} 44q0-17 17-17h{ams.width - 50}q17 0 17 17v26H{ams.x + 8}z"
      fill="#10151b"
      opacity=".72"
    />
    {#each rolls as color, i}
      {const x = $derived(small ? 44 : 18 + i * 21.5)}
      {const width = $derived(small ? 32 : 18)}
      <rect {x} y="38" {width} height="28" rx="3" fill={color} /><rect
        {x}
        y="43"
        {width}
        height="5"
        fill="#fff"
        opacity=".3"
      />
    {/each}
    <path
      d="M{ams.x + 12} 84h{ams.width - 24}"
      stroke="#fff"
      stroke-opacity=".16"
      stroke-width="3"
      stroke-linecap="round"
    />
  {:else if drawing === "lite"}
    {@render shade("#5a6470", "#2a313a")}
    <path d={outline} fill={body} />
    {#each [[35, 46, 15], [85, 46, 15], [30, 73, 20], [90, 73, 20]] as [cx, cy, r], i (i)}
      <circle {cx} {cy} {r} fill={rolls[i] ?? rolls[0]} />
      <circle {cx} {cy} r={r * 0.38} fill="#c9cdd2" /><circle {cx} {cy} r={r * 0.18} fill="#2a2d31" />
    {/each}
    <rect x="53" y="17" width="14" height="86" rx="7" fill="#868d96" stroke="#565d66" stroke-width="1.5" />
    <rect x="24" y="100" width="72" height="11" rx="4" fill="#73777d" />
  {:else if drawing === "printer"}
    {@render shade("#545c66", "#262b32")}
    <path d={outline} fill={body} /><path d="M26 38h68v58H26z" fill="#dfe9f2" /><path
      d="M34 84h52v5H34z"
      fill="#3b444f"
    />
    <path d="M52 44h16v12l-5 7h-6l-5-7z" fill="#4c5662" /><path d="M26 22h26v10H26z" fill="#0f1419" />
  {:else if drawing === "tube"}
    {#each [{ r: 40, color: "#dfe6ed" }, { r: 34, color: "#eef3f7" }, { r: 28, color: "#d3dce5" }] as { r, color }}
      <circle cx="60" cy="60" {r} fill="none" stroke={color} stroke-width="6" /><circle
        cx="59"
        cy="58.5"
        {r}
        fill="none"
        stroke="#fff"
        stroke-opacity=".8"
        stroke-width="1.4"
      />
    {/each}
    <path d="M92 88q10 12 20 10" fill="none" stroke="#e4eaf0" stroke-width="6" stroke-linecap="round" /><rect
      x="52"
      y="16"
      width="16"
      height="24"
      rx="3"
      fill="#2f3b49"
    />
  {:else if drawing === "bottle"}
    {@render shade("#f7f9fb", "#cbd3dc", true)}
    <path d={outline} fill={body} /><path d="M52 14h16v14H52z" fill={label} /><path d="M42 56h36v32H42z" fill={label} />
    <path d="M48 66h24M48 74h16" stroke="#fff" stroke-opacity=".75" stroke-width="3" stroke-linecap="round" />
  {:else if drawing === "tool"}
    {@render shade("#eef1f4", "#98a2ae")}
    <path d="M34 67l13-8h26l13 8v34q0 4-4 4H38q-4 0-4-4z" fill={body} /><path
      d="M52 14h16q5 0 5 5v44H47V19q0-5 5-5z"
      fill="#1f7f8c"
    />
    <circle cx="60" cy="23" r="4" fill="#0006" /><path d="M36 98h48" stroke="#fff" stroke-width="2" opacity=".7" />
  {:else if drawing === "rack"}
    {@render shade("#6a727c", "#3a414a")}
    {#if prints}
      <path d="M40 70h40v19H40z" fill={/high[- ]flow/.test(words) ? "#d8672b" : "#aab2bc"} />
      <path d="M52 89h16l-6 15h-4z" fill={tip} />
      {#if p.size}<text
          x="60"
          y="84.5"
          text-anchor="middle"
          font-size="13.5"
          font-weight="700"
          fill={/high[- ]flow/.test(words) ? "#fff" : "#1f2731"}
          font-family="var(--din)"
        >
          {p.size}
        </text>{/if}
    {:else}<path d="M53 72h14v17l-7 15-7-9z" fill="#d3dae2" />{/if}
    <rect x="31" y="14" width="58" height="58" rx="7" fill={body} />
    <path d="M38 14.75h44" stroke="#fff" stroke-opacity=".4" stroke-width="1.5" stroke-linecap="round" />
    <circle cx="60" cy="47" r="18" fill="#171b20" stroke="#c4c9ce" stroke-opacity=".7" stroke-width="1.5" />
    {#each [0, 72, 144, 216, 288] as turn (turn)}<path
        d="M60 44q3-13 12-9q-1 9-10 12z"
        fill="#56606b"
        transform="rotate({turn} 60 47)"
      />{/each}
    <circle cx="60" cy="47" r="5" fill="#8d97a2" /><circle cx="60" cy="22" r="4" fill="#0007" />
  {:else if drawing === "bag"}
    {@render shade("#ffffff", "#d5dce4")}
    <path d={outline} fill={body} /><path
      d="M27 32h66"
      stroke="#0000001f"
      stroke-width="2"
      stroke-dasharray="4 3"
    /><circle cx="60" cy="25" r="4" fill="#0005" />
    <rect x="38" y="46" width="44" height="40" rx="5" fill={label} /><path
      d="M45 58h30M45 66h30M45 74h18"
      stroke="#fff"
      stroke-opacity=".8"
      stroke-width="3"
      stroke-linecap="round"
    />
  {:else}
    <path d="M20 38l40 18v50L20 86z" fill="#6d7f95" /><path d="M100 38L60 56v50l40-20z" fill="#55667b" /><path
      d="M20 38l40-18 40 18-40 18z"
      fill="#93a4b8"
    />
    <path d="M40 29l40 18v14" fill="none" stroke="#fff" stroke-opacity=".45" stroke-width="5" />
  {/if}
</svg>
