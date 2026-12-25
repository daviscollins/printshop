<script lang="ts">
  import { post } from "../lib/api";
  import { GUEST } from "../lib/browser";
  import { attempt, loadProjects } from "../store.svelte";

  type Target = { project: string } | { path: string };
  let {
    on,
    target,
    labeled = false,
  }: {
    on: boolean;
    target: Target;
    /** A button with words, instead of just the bookmark. */ labeled?: boolean;
  } = $props();

  // Changes at once, and goes back if it couldn't be saved
  let saving = $state(false);
  const shown = $derived(saving ? !on : on);

  const toggle = () =>
    attempt(async () => {
      if (saving) return;
      const want = !on;
      saving = true;
      try {
        await post("/api/project/favorite", { ...target, on: want });
        await loadProjects(() => (saving = false));
        return want ? "Added to favorites" : "Removed from favorites";
      } finally {
        saving = false;
      }
    });
</script>

{#snippet bookmark()}<svg viewBox="0 0 14 18" aria-hidden="true">
    <path d="M1.5 1h11v15.5L7 12.3 1.5 16.5z" />
  </svg>{/snippet}

{#if GUEST}
  <!-- Favorites are the owner's -->
{:else if labeled}
  <button class="btn bmw" aria-pressed={shown} onclick={toggle}>
    {@render bookmark()}{shown ? "Favorite" : "Add to favorites"}
  </button>
{:else}
  <button
    class={["bm", saving && "pop"]}
    aria-pressed={shown}
    aria-label="Favorite"
    title={shown ? "Remove from favorites" : "Add to favorites"}
    onclick={toggle}
  >
    {@render bookmark()}
  </button>
{/if}
