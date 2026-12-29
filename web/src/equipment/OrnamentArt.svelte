<script lang="ts">
  import type { Ornament } from "./decor";
  import PlantArt from "./PlantArt.svelte";

  let { kind }: { kind: Ornament } = $props();
</script>

{#if kind === "plant"}
  <PlantArt />
{:else if kind === "mug"}
  <svg class="ornament" viewBox="0 0 90 78" aria-hidden="true">
    <path d="M62 22h9q13 0 13 17T70 57h-9" fill="none" stroke="#c9a227" stroke-width="8" />
    <path d="M8 8h58v60q0 10-10 10H18Q8 78 8 68z" fill="#e8c23f" />
    <path d="M50 8h16v60q0 10-10 10h-9q5-3 5-12z" fill="#c9a227" />
    <ellipse cx="37" cy="8" rx="29" ry="7" fill="#f4d766" /><ellipse cx="37" cy="9" rx="24" ry="4.6" fill="#4a2d1c" />
  </svg>
{:else if kind === "cactus"}
  <svg class="ornament" viewBox="0 0 90 124" aria-hidden="true">
    <path
      d="M45 84V22M45 66H24q-6 0-6-7V44M45 56h20q6 0 6-7V36"
      fill="none"
      stroke="#4d8f4f"
      stroke-width="20"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
    <path d="M41 82V20M49 82V20M18 58V44M71 50V36" stroke="#6ab56a" stroke-width="2.4" stroke-linecap="round" />
    <path d="M45 12l-9-7 3 9zM45 12l9-7-3 9zM45 13V1" fill="#e58a9b" stroke="#e58a9b" stroke-width="3" />
    <path d="M20 78h50l-6 42q-1 4-5 4H31q-4 0-5-4z" fill="#b9633d" /><path d="M16 74h58v12H16z" fill="#cf7a50" />
  </svg>
{:else}
  <svg class="ornament" viewBox="0 0 90 84" aria-hidden="true">
    <path d="M4 40q10 6 22 6h32q22 0 22 16T60 82H30Q4 82 4 40z" fill="#f2c637" />
    <path d="M24 82h36q20 0 20-18-10 12-34 12T10 66q4 16 14 16z" fill="#d9a520" />
    <circle cx="58" cy="27" r="22" fill="#f7d34f" />
    <path d="M76 22q12 1 13 6-3 7-15 6z" fill="#e2792f" /><path d="M75 28h14q-3 7-15 6z" fill="#c4601f" />
    <circle cx="64" cy="21" r="3.6" fill="#23201c" /><circle cx="65.2" cy="19.8" r="1.2" fill="#fff" />
    <path d="M20 54q14-6 30 0-2 14-16 14-12 0-14-14z" fill="#e0ae25" />
  </svg>
{/if}
