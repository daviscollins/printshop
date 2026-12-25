<script lang="ts">
  // A spool that's still in its box
  import type { Look } from "../types";
  import { paint } from "./paint";

  let { look }: { look: Look } = $props();
</script>

<span class="box" aria-hidden="true">
  <span><u>{look.line.replace(/^Support for.*/, "Support")}</u><em style:--c={paint(look).css}></em></span>
</span>
