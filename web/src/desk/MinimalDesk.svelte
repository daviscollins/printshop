<script lang="ts">
  // The top of the page without the desk: the header, and the printer on one card
  import type { Snippet } from "svelte";
  import Header from "../shell/Header.svelte";
  import { lamp } from "./lamp.svelte";

  let { children }: { children: Snippet } = $props();
</script>

<section class="desk minimal">
  <div class="wrap">
    <Header>
      <button class="dark" aria-label="Dark" aria-pressed={!lamp.on} title="Light or dark" onclick={lamp.toggle}>
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path d="M9 18h6M10 21h4M12 3a6 6 0 0 0-3.6 10.8c.5.4.8 1 .8 1.6h5.6c0-.6.3-1.2.8-1.6A6 6 0 0 0 12 3Z" />
        </svg>
      </button>
    </Header>
    {@render children()}
  </div>
</section>
