<script lang="ts">
  // Importing a Bambu order: pick the files, then check what was read
  import { messageOf, upload } from "../lib/api";
  import { dialog } from "../lib/dialog.svelte";
  import { dropZone } from "../lib/drop";
  import { combine, type Order, type Reading } from "./order";
  import OrderReview from "./OrderReview.svelte";
  import { forReading } from "./picture";

  let order = $state.raw<Order>();
  let text = $state("");
  let error = $state("");
  let progress = $state("");

  async function read(files: Blob[]) {
    if (!files.length || progress) return;
    error = "";
    const readings: Reading[] = [];
    try {
      for (const file of files) {
        const name = file instanceof File ? file.name + ": " : "";
        progress = files.length > 1 ? `Reading ${readings.length + 1} of ${files.length}` : "Reading";
        try {
          readings.push(await upload<Reading>("/api/order/read", await forReading(file), "couldn't be read"));
        } catch (e) {
          throw new Error(name + messageOf(e));
        }
      }
      const combined = combine(readings);
      if (combined.items.length) order = combined;
      else
        error =
          "No filament or accessories were found in that. The part of the order that lists each item with its price works best.";
    } catch (e) {
      error = messageOf(e);
    } finally {
      progress = "";
    }
  }
  function readText() {
    if (text.trim()) read([new Blob([text.trim()], { type: "text/plain" })]);
    else error = "Paste the text first, or choose a file above.";
  }
  function onpaste(e: ClipboardEvent) {
    const files = [...(e.clipboardData?.files ?? [])];
    if (!files.length || order) return;
    e.preventDefault();
    read(files);
  }
</script>

<svelte:document {onpaste} />

{#if order}
  <OrderReview {order} onback={() => (order = undefined)} />
{:else}
  <div class="dh">
    <div>
      <!-- svelte-ignore a11y_autofocus -->
      <h2 id="dt" tabindex="-1" autofocus>Import a Bambu order</h2>
      <div class="muted">You'll check the list before anything is added.</div>
    </div>
  </div>
  <div class="imp">
    <label class="drop" {@attach dropZone(read)}>
      {#if progress}<b>{progress}</b>
      {:else}
        <input
          type="file"
          multiple
          accept="image/*,.eml,.pdf,.txt,.html"
          onchange={e => read([...(e.currentTarget.files ?? [])])}
        />
        <b>Choose or drop screenshots, a saved email or a PDF</b><br />You can also paste a screenshot here
      {/if}
    </label>
    <label class="muted">
      Or paste the email's text<textarea aria-label="Email text" bind:value={text}></textarea>
    </label>
    <p class="err" role="alert">{error}</p>
    <div class="acts">
      <span class="sp"></span><button class="btn quiet" onclick={dialog.close}>Cancel</button><button
        class="btn go"
        disabled={!!progress}
        onclick={readText}
      >
        Read text
      </button>
    </div>
  </div>
{/if}
