<script lang="ts">
  // Settings, who's here, signing out, and whether there's an update
  import Guests from "../guests/Guests.svelte";
  import { get, post } from "../lib/api";
  import { GUEST } from "../lib/browser";
  import { dialog } from "../lib/dialog.svelte";
  import { attempt, shop } from "../store.svelte";
  import Settings from "./Settings.svelte";
  import { isRunning } from "../lib/updates";
  import { openUpdates } from "./updates";
  import type { Guest } from "../types";

  const update = $derived(shop.data?.update);
  const installing = $derived(isRunning(update?.progress));

  let { site }: { /** The public address, or "" if there isn't one. */ site: string } = $props();
  const signedIn = $derived(GUEST || site === location.hostname); // nobody has to sign in at home

  const openGuests = () => attempt(async () => dialog.open(Guests, { guests: await get<Guest[]>("/api/guests") }));
  const signOut = () =>
    attempt(async () => {
      await post("/api/auth/out");
      try {
        sessionStorage.out = 1; // so the sign-in page doesn't ask for the passkey right away
      } catch {
        // It'll ask
      }
      location.reload();
    });
</script>

<footer id="who">
  {#if GUEST}<span>You're here as a guest, so you can look but not change anything.</span>
  {:else}<button class="linkish etch" onclick={() => dialog.open(Settings, {})}>Settings</button>{#if site}<button
        class="linkish etch"
        onclick={openGuests}
      >
        Guests
      </button>{/if}{/if}
  {#if signedIn}<button class="linkish etch" onclick={signOut}>Sign out</button>{/if}
  {#if installing || update?.notice}<button class="linkish etch" onclick={openUpdates}>
      {installing ? "Installing update" : "Update available"}
    </button>{/if}
  <!-- updated, but reloading by itself would lose what's being typed -->
  {#if shop.outdated}<button class="linkish etch" onclick={() => location.reload()}>Reload</button>{/if}
</footer>
