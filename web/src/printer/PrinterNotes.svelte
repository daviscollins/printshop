<script lang="ts">
  // What there is to say about the connection: not set up, not connected, or saved as another model
  import { post } from "../lib/api";
  import { GUEST } from "../lib/browser";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { aModel, modelOf } from "../lib/models";
  import { Saver } from "../lib/save.svelte";
  import { toast } from "../lib/toast.svelte";
  import { openSetup } from "../setup/open";
  import { load, shop } from "../store.svelte";
  import type { Printer } from "../types";

  let { printer }: { printer: Printer } = $props();

  // Connected before printshop knew this model, so it was saved as another
  const found = $derived(modelOf(shop.data?.found));
  const saver = new Saver();
  let switching = $state(false);
  async function switchModel() {
    const to = found!;
    const printer = shop.data!.desk;
    switching = true;
    await saver.run(async () => {
      await post("/api/setup/printer", { printer, model: to.id });
      await load();
      toast(`Switched to ${to.name}`);
    });
    switching = false;
  }
</script>

{#if found}
  <div class="note found">
    <b>This is {aModel(found.name)}, but printshop has it as {aModel(modelOf(shop.data?.model)?.name ?? "")}</b><br
    />Your spools, history and connection stay when you switch.<br /><button
      class="btn go"
      disabled={switching}
      onclick={switchModel}
    >
      Switch to {found.name}
    </button><ErrorLine {saver} />
  </div>
{/if}

{#if printer.status === "off"}
  <div class="note">
    <b>Connect the printer to see what's in the AMS.</b>{#if !GUEST}<br />Setup can also import your filament library
      from Bambu.<br /><button class="btn go" onclick={() => openSetup()}>Set up printer</button>{/if}
  </div>
{:else if printer.status !== "online"}
  <div class="note">
    <b>{printer.status === "connecting" ? "Connecting to the printer" : "Printer not connected"}</b><br
    />{printer.error}{printer.units?.length ? " These are the last spools it reported." : ""}
  </div>
{/if}
