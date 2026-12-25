<script lang="ts">
  import type { Saver } from "./save.svelte";

  let { saver }: { saver: Saver } = $props();
</script>

<p class="err" role="alert" bind:this={saver.line}>{saver.error}</p>
