<script lang="ts">
  // The one dialog that every card opens in. See dialog.svelte.ts.
  import { shop } from "../store.svelte";
  import { dialog } from "./dialog.svelte";
  import { toaster } from "./toast.svelte";

  function onkeydown(e: KeyboardEvent & { currentTarget: HTMLDialogElement }) {
    // The browser only does this for modal ones
    if (e.key === "Escape" && !e.currentTarget.matches(":modal")) dialog.dismiss();
  }
  function oncancel(e: Event) {
    if (e.target !== e.currentTarget || (!dialog.isOver && dialog.mayClose())) return;
    e.preventDefault();
    if (dialog.isOver) dialog.dismiss(); // only the card on top
  }
  function oninput(e: Event) {
    if ((e.target as Element).closest("#ed")) dialog.dirty = true;
  }
  function answer(act: () => void) {
    dialog.question = null;
    act();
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
  <!-- The page's own announcements aren't read out while a card is open -->
  <div class="sr" role="status">{toaster.showing ? toaster.text : ""}</div>
  <!-- it was updated while this was open, and reloading now would lose what's in it -->
  {#if shop.outdated && dialog.card && !dialog.card.onlyShows && !dialog.question}
    <div class="ask" role="status">
      <span>printshop was updated.</span>
      <button class="btn go" onclick={() => location.reload()}>Reload</button>
    </div>
  {/if}
  {#if dialog.question}
    {const { text, yes, no, act, harmless } = dialog.question}
    <div class="ask" role="alert">
      <span class={{ long: text.length > 60 }}>{text}</span>
      <button class={["btn", harmless ? "go" : "quiet danger"]} onclick={() => answer(act)}>{yes}</button>
      <button class={["btn", harmless ? "quiet" : "go"]} onclick={() => (dialog.question = null)}>{no}</button>
    </div>
  {/if}
</dialog>

<style>
  /* Left where it falls, it's a pixel below the card, which then scrolls: Windows shows a scrollbar for it */
  .sr {
    top: 0;
  }
</style>
