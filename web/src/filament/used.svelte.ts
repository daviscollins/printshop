// The filament that was used, for the counter on the wall and the card it opens.
import { USAGE_URL } from "../lib/address";
import { get } from "../lib/api";
import { GUEST } from "../lib/browser";
import { dialog } from "../lib/dialog.svelte";
import { morph } from "../lib/morph";
import { shop } from "../store.svelte";
import { dressUsage } from "./looks";
import type { Usage } from "../types";
import UsageCard from "./UsageCard.svelte";

export const used = $state<{ usage: Usage | null; open: boolean }>({ usage: null, open: false });

/** The owner can keep it from guests. */
export const maySeeUsage = () => !GUEST || !shop.data?.settings.hide_usage;

export async function loadUsage() {
  try {
    used.usage = dressUsage(await get<Usage>("/api/usage"), shop.data?.spools ?? []);
  } catch {
    // It's asked again when something changes, and load() says when the server is gone
  }
}

/** Takes the counter off the wall to look into it. `from` is its wheels, or nothing when a link opens it. */
export function openUsage(from?: HTMLElement | null) {
  morph(
    from,
    () => document.querySelector("#ucover .odo"),
    () => {
      dialog.open(UsageCard, {}, { size: "wide", url: USAGE_URL, onclose: () => (used.open = false) });
      used.open = true;
    },
  );
}
