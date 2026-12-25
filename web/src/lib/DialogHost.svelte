<script lang="ts">
  // The one dialog that every card opens in. See dialog.svelte.ts.
  import { dialog } from "./dialog.svelte";

  function onkeydown(e: KeyboardEvent & { currentTarget: HTMLDialogElement }) {
    // The browser only does this for modal ones
    if (e.key === "Escape" && !e.currentTarget.matches(":modal")) dialog.dismiss();
  }
  function oncancel(e: Event) {
    if (e.target === e.currentTarget && !dialog.mayClose()) e.preventDefault();
  }
  function oninput(e: Event) {
    if ((e.target as Element).closest("#ed")) dialog.dirty = true;
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events -->
<dialog
  id="dlg"
  aria-labelledby="dt"
  class={[dialog.card?.size, dialog.card?.beside && "beside"]}
  bind:this={dialog.element}
  onclick={e => e.target === e.currentTarget && dialog.dismiss()}
  {oncancel}
  {onkeydown}
  {oninput}
  onclose={() => dialog.closed()}
>
  {#key dialog.card}
    {#if dialog.card}
      {const Card = dialog.card.component}
      <Card {...dialog.card.props} />
    {/if}
  {/key}
  {#if dialog.asking}
    <div class="ask" role="alert">
      <span>You have unsaved changes.</span>
      <button class="btn quiet danger" onclick={dialog.close}>Discard them</button>
      <button class="btn go" onclick={() => (dialog.asking = false)}>Keep editing</button>
    </div>
  {/if}
</dialog>
