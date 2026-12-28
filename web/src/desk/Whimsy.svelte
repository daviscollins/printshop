<script lang="ts">
  // Why an H3C or P3C starts with the minimal desk, and the way back to the other one
  import { dialog } from "../lib/dialog.svelte";
  import type { Model } from "../lib/models";
  import { prefs } from "../lib/prefs.svelte";
  import type { Look } from "./minimal";
  import PawPrint from "./PawPrint.svelte";

  let { model }: { model: Model } = $props();
  const COUNTS: Record<number, string> = { 7: "seven", 9: "nine" };

  function choose(look: Look) {
    prefs.desk = look;
    dialog.close();
  }
</script>

<div class="dh">
  <PawPrint />
  <div>
    <!-- svelte-ignore a11y_autofocus -->
    <h2 id="dt" tabindex="-1" autofocus>Where'd the whimsy go?</h2>
    <div class="muted">Your {model.name} starts with the minimal desk</div>
  </div>
</div>
<p>
  The {model.name} has {COUNTS[model.tools] ?? model.tools} slots and a rack of tools, which is a lot for the standard desk
  to fit. The minimal one shows all the same things on a single card.
</p>
<p>
  The standard desk is busier, with a lamp, loose tools and two cats. You can switch to it now, or any time in Settings.
</p>
<div class="acts">
  <button class="btn quiet other" onclick={() => choose("standard")}>Use the standard desk</button>
  <span class="sp"></span><button class="btn go" onclick={() => choose("minimal")}>Keep it minimal</button>
</div>

<style>
  .dh :global(svg) {
    flex: none;
    width: 64px;
    height: 64px;
    margin: 0 -6px;
    fill: #6a7482;
  }
  p {
    margin: 0 24px 12px;
  }
  .acts {
    margin: 18px 24px 22px;
  }
  /* A quiet button has no edge to see, so its words are what line up with the text above */
  .other {
    margin-left: -15px;
  }
</style>
