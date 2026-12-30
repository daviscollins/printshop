<script lang="ts">
  // What the demo opens with: what this is, and where it comes from
  import { dialog } from "../lib/dialog.svelte";
  import { freshStart } from "./fresh";
  import { SOURCE } from "./source";

  /** What owners of a Bambu printer already do, and what comes of it here. The README has the whole list. */
  const HOOKS = [
    ["Order filament", "Drop in the receipt, and it's on the way"],
    ["Scan a spool in Bambu Handy", "It's on the shelf"],
    ["Load the AMS", "It's in its slot on the desk"],
    ["Start a print", "It shows live, and its spools go down"],
    ["Save a file", "It's in its project, in 3D"],
  ];
</script>

<div class="dh">
  <img src="/icon.svg" alt="" width="64" height="64" />
  <div>
    <!-- svelte-ignore a11y_autofocus -->
    <h2 id="dt" tabindex="-1" autofocus>Welcome to printshop</h2>
    <div class="muted">Self-hosted filament, project and print tracker for Bambu Lab printers</div>
  </div>
</div>
<p><b>Keep printing the way you do now.</b> printshop picks it up from there.</p>
<dl>
  {#each HOOKS as [you, then] (you)}
    <dt>{you}</dt>
    <dd>{then}</dd>
  {/each}
</dl>
<p>This is a demo with made-up data, so change anything you like. It all resets when you reload.</p>
<div class="acts">
  <button class="btn quiet fresh" onclick={freshStart}>See a fresh install</button>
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
  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    margin: 0 24px 14px;
    border-bottom: 1px solid #5a677a40;
  }
  dt,
  dd {
    margin: 0;
    padding: 7px 0;
    border-top: 1px solid #5a677a40;
  }
  dt {
    padding-right: 24px;
    font-weight: 600;
  }
  @container card (max-width: 480px) {
    dl {
      grid-template-columns: 1fr;
    }
    dt {
      padding: 7px 0 0;
    }
    dd {
      padding-top: 0;
      border-top: 0;
    }
  }
  .acts {
    margin: 18px 24px 22px;
  }
  /* A quiet button has no edge to see, so its words are what line up with the text above */
  .fresh {
    margin-left: -15px;
  }
</style>
