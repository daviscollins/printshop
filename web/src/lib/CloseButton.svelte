<script lang="ts">
  // Close, for the corner of a card
  import { dialog } from "./dialog.svelte";
</script>

<button class="x" aria-label="Close" title="Close" onclick={dialog.close}>
  <svg viewBox="0 0 14 14" aria-hidden="true"><path d="M1 1l12 12M13 1L1 13" /></svg>
</button>
