<script lang="ts">
  // Who can look around, and links for new guests
  import { get, post } from "../lib/api";
  import { dialog } from "../lib/dialog.svelte";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { day } from "../lib/format";
  import { Saver } from "../lib/save.svelte";
  import { toast } from "../lib/toast.svelte";
  import type { Guest } from "../types";

  let { guests: initial }: { guests: Guest[] } = $props();
  // svelte-ignore state_referenced_locally
  let guests = $state.raw(initial);
  let name = $state("");
  let link = $state("");
  let linkField = $state<HTMLInputElement>();
  const saver = new Saver();

  const refresh = async () => (guests = await get<Guest[]>("/api/guests"));

  const invite = (e: SubmitEvent) => {
    e.preventDefault();
    saver.run(async () => {
      link = (await post<{ url: string }>("/api/guest/new", { name })).url;
      name = "";
      await refresh();
    });
  };
  const remove = (guest: Guest) =>
    saver.run(async () => {
      await post("/api/guest/remove", { id: guest.id });
      link = "";
      await refresh();
    }, "Removed. They're signed out.");

  async function copy() {
    try {
      await navigator.clipboard.writeText(link);
      toast("Link copied");
    } catch {
      linkField?.focus(); // selects it
      toast("Press Copy to finish");
    }
  }
  const share = () => navigator.share({ title: "printshop", url: link }).catch(() => {}); // closed without sharing
</script>

<div class="dh">
  <div>
    <!-- svelte-ignore a11y_autofocus -->
    <h2 id="dt" tabindex="-1" autofocus>Guests</h2>
    <div class="muted">
      A guest can see your filament, prints and projects, but can't change anything. Secret projects stay hidden.
    </div>
  </div>
</div>
<div class="imp">
  {#if link}
    <div class="gurl">
      <label class="muted">
        Send them this link. It's only shown once.<input
          readonly
          value={link}
          style="margin-top:5px"
          bind:this={linkField}
          onfocus={e => e.currentTarget.select()}
        />
      </label>
      <div class="bts">
        <button class="btn go" onclick={copy}>Copy link</button>{#if "share" in navigator}<button
            class="btn"
            onclick={share}
          >
            Share
          </button>{/if}
      </div>
    </div>
  {/if}
  {#if guests.length}
    <div class="gl">
      {#each guests as guest (guest.id)}
        <div>
          <span>
            {guest.name}<small>{guest.seen ? "Last signed in " + day(guest.seen) : "Hasn't used the link yet"}</small>
          </span><button class="btn" onclick={() => remove(guest)}>Remove</button>
        </div>
      {/each}
    </div>
  {/if}
  <form class="gadd" onsubmit={invite}>
    <input required maxlength="60" placeholder="Who is it for?" aria-label="Who is it for?" bind:value={name} /><button
      class={["btn", { go: !link }]}
    >
      Make a link
    </button>
  </form>
  <ErrorLine {saver} />
  <div class="acts"><span class="sp"></span><button class="btn quiet" onclick={dialog.close}>Close</button></div>
</div>
