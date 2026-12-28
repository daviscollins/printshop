<script lang="ts">
  // The name, and what can be added on the open tab
  import type { Snippet } from "svelte";
  import Wordmark from "../desk/Wordmark.svelte";
  import AddPart from "../equipment/AddPart.svelte";
  import { addSpool } from "../filament/pick-up.svelte";
  import { GUEST } from "../lib/browser";
  import { dialog } from "../lib/dialog.svelte";
  import ImportOrder from "../orders/ImportOrder.svelte";
  import NewProject from "../projects/NewProject.svelte";
  import { shop } from "../store.svelte";

  let { children }: { /** Goes after the buttons. */ children?: Snippet } = $props();
</script>

<header>
  <div id="ttl">
    <Wordmark />
    <div class="sum" role="status">{shop.unreachable ? "Can't reach the printshop server" : ""}</div>
  </div>
  {#if !GUEST}
    <div class="hb">
      {#if shop.tab !== "projects"}<button class="key" onclick={() => dialog.open(ImportOrder, {})}>
          Import order
        </button>{/if}
      {#if shop.tab === "filament"}<button class="key y" onclick={() => addSpool()}>Add spool</button>
      {:else if shop.tab === "equipment"}<button class="key y" onclick={() => dialog.open(AddPart, {})}>
          Add accessory
        </button>
      {:else}<button class="key y" onclick={() => dialog.open(NewProject, {})}>New project</button>{/if}
    </div>
  {/if}
  {@render children?.()}
</header>
