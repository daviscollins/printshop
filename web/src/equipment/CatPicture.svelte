<script lang="ts">
  // A framed picture of one of the cats, with the colors their paws have on the desk
  import type { Picture } from "./decor";

  let { cat }: { cat: Picture } = $props();
  const LOOKS = {
    ari: { wall: "#a9c4c6", coat: "#8b857f", dark: "#5a5550", white: "#f6f4f1", eye: "#a9bd62", nose: "#c98f8a" },
    wyatt: { wall: "#8fb0b8", coat: "#e2a262", dark: "#bd7536", white: "#fff1de", eye: "#d6a032", nose: "#cf8274" },
  };
  const look = $derived(LOOKS[cat]);
</script>

<svg class="picture" viewBox="0 0 148 184" aria-hidden="true">
  <rect width="148" height="184" rx="4" fill="#3a2b20" />
  <path d="M4 4h140l-10 10H14z" fill="#5b4534" />
  <path d="M10 10h128v164H10z" fill="#f4f1ea" />
  <svg x="22" y="22" width="104" height="140" viewBox="0 0 104 140">
    <rect width="104" height="140" fill={look.wall} />
    <path d="M14 140Q12 100 34 88h36q22 12 20 52z" fill={look.coat} />
    {#if cat === "wyatt"}
      <!-- his long coat -->
      <path d="M16 62l-8 8 9 2-6 9 11-1-2 10 11-5 21 13 21-13 11 5-2-10 11 1-6-9 9-2-8-8z" fill={look.coat} />
    {/if}
    <path d="M36 90q16 12 32 0 4 30-16 40-20-10-16-40z" fill={look.white} />
    <path d="M17 112l13 3M16 124l13 2M87 112l-13 3M88 124l-13 2" stroke={look.dark} stroke-width="4" />
    <path d="M20 52L18 16 42 32zM84 52L86 16 62 32z" fill={look.coat} />
    <path d="M24 42L23 25 36 34zM80 42L81 25 68 34z" fill={look.nose} opacity=".7" />
    <ellipse cx="52" cy="60" rx="36" ry="32" fill={look.coat} />
    <path
      d="M52 30v14M42 31l2 12M62 31l-2 12M17 56l12 3M17 66l12 1M87 56l-12 3M87 66l-12 1"
      stroke={look.dark}
      stroke-width="4"
      stroke-linecap="round"
    />
    <path d="M52 60q6 8 14 12 0 18-14 19-14-1-14-19 8-4 14-12z" fill={look.white} />
    <g fill={look.eye}><ellipse cx="37" cy="58" rx="7" ry="6.5" /><ellipse cx="67" cy="58" rx="7" ry="6.5" /></g>
    <g fill="#1d1b19"><ellipse cx="37" cy="58" rx="3" ry="5.5" /><ellipse cx="67" cy="58" rx="3" ry="5.5" /></g>
    <path d="M47 71h10l-5 6z" fill={look.nose} />
    <path d="M52 77v3q-3 5-8 3M52 80q3 5 8 3" stroke={look.dark} stroke-width="1.8" fill="none" />
  </svg>
</svg>
