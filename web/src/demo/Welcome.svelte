<script lang="ts">
  // What the demo opens with: what this is, and where it comes from
  import { dialog } from "../lib/dialog.svelte";
  import { SOURCE } from "./source";
</script>

<div class="dh">
  <img src="/icon.svg" alt="" width="64" height="64" />
  <div>
    <!-- svelte-ignore a11y_autofocus -->
    <h2 id="dt" tabindex="-1" autofocus>Welcome to printshop</h2>
    <div class="muted">Self-hosted filament, project and print tracker for Bambu Lab printers</div>
  </div>
</div>
<p>
  It keeps track of the spools on the shelf, what the printer is doing, and every project with its versions and 3D
  models.
</p>
<p>This is a demo with made-up data, so change anything you like. It all resets when you reload.</p>
<div class="acts">
  <span class="sp"></span><a class="btn quiet" href={SOURCE}>View on GitHub</a><button
    class="btn go"
    onclick={dialog.close}
  >
    Look around
  </button>
</div>

<style>
  img {
    flex: none;
  }
  p {
    margin: 0 24px 12px;
  }
  .acts {
    margin: 18px 24px 22px;
  }
</style>
