// What the whole page shares: the latest data from the server, and which tab is open.
import { fromOldLink, tabUrl } from "./lib/address";
import { dress } from "./filament/looks";
import { get, messageOf } from "./lib/api";
import { storage } from "./lib/browser";
import { dialog } from "./lib/dialog.svelte";
import { sitAt } from "./lib/desks";
import { toast } from "./lib/toast.svelte";
import { isLongAway, isRunning, whatWentWrong } from "./lib/updates";
import type { CatalogColor, ProjectList, ServerState } from "./types";

export type Tab = "filament" | "equipment" | "projects";
export const TABS: Record<Tab, string> = { filament: "Filament", equipment: "Equipment", projects: "Projects" };
const TAB_URLS: Record<Tab, string> = { filament: "/", equipment: "/equipment", projects: "/projects" };

/** The tab the address is for. */
function tabInUrl(): Tab {
  const url = fromOldLink(location.hash);
  if (url) history.replaceState(history.state, "", url);
  const here = tabUrl(location.pathname);
  return (Object.keys(TABS) as Tab[]).find(tab => TAB_URLS[tab] === here) ?? "filament";
}

class Shop {
  /** The latest /api/state, replaced whole every few seconds. */
  sent = $state.raw<ServerState | null>(null);
  /** The printer whose desk was last used on this device. */
  #deskAt = $state(storage.get("deskAt"));
  /** Bambu's filament colors. */
  catalog = $state.raw<CatalogColor[]>([]);
  /** The state at that desk, with every filament looking as it should. */
  data = $derived(this.sent && sitAt(dress(this.sent, this.catalog), this.#deskAt));
  /** The latest /api/projects. */
  projects = $state.raw<ProjectList | null>(null);
  tab = $state(tabInUrl());
  /** The first load failed, so there's nothing to show. */
  unreachable = $state(false);
  /** The server didn't answer the last time. */
  away = $state(false);
  /** When it stopped answering, and whether that's longer than an update takes. */
  awaySince = 0;
  longAway = $state(false);
  /** The server is another version than the one this page came from. */
  outdated = $state(false);

  /** Moves to a printer's desk at once. goTo() in shell/moving.svelte.ts slides there. */
  sitAt(printer: string) {
    this.#deskAt = printer;
    storage.set("deskAt", printer);
  }

  showTab(tab: Tab) {
    this.tab = tab;
    history.replaceState(history.state, "", TAB_URLS[tab]);
  }
}

export const shop = new Shop();

export async function load() {
  try {
    const before = shop.sent?.update;
    shop.sent = await get<ServerState>("/api/state");
    shop.unreachable = shop.away = shop.longAway = false;
    shop.awaySince = 0;
    const now = shop.sent.update;
    if (before && now && now.version !== before.version) shop.outdated = true;
    if (shop.outdated) moveOn();
    if (!before && now && reloaded.take()) toast(`This is now printshop ${now.version}`);
    const failed = isRunning(before?.progress) && whatWentWrong(now?.progress);
    if (failed && !dialog.card?.onlyShows) toast("The update didn't work. Settings says why.");
  } catch {
    shop.away = true;
    shop.awaySince ||= Date.now();
    shop.longAway = isRunning(shop.data?.update?.progress) && isLongAway(shop.awaySince, Date.now());
    if (!shop.data) shop.unreachable = true;
    else if (!isRunning(shop.data.update?.progress)) toast("Lost connection to printshop");
    else if (!dialog.card?.onlyShows)
      toast(shop.longAway ? "printshop isn't back. Check its computer." : "printshop is restarting");
  }
}

/** Reloads after an update, unless something would be lost. It's tried again with every load. */
function moveOn() {
  const typing = document.activeElement?.matches("input, textarea, select, [contenteditable]");
  if (typing || (dialog.isOpen && !dialog.card?.onlyShows)) return;
  reloaded.set();
  location.reload();
}

/** Whether this page reloaded itself for an update, so it can say so once. */
const reloaded = {
  set() {
    try {
      sessionStorage.setItem("updated", "1");
    } catch {
      // Then it doesn't say so
    }
  },
  take() {
    try {
      const was = sessionStorage.getItem("updated");
      sessionStorage.removeItem("updated");
      return !!was;
    } catch {
      return false;
    }
  },
};

/** `first` runs right before the new list shows, for changes that have to happen together with it. */
export async function loadProjects(first?: () => void) {
  const rev = shop.projects?.rev;
  try {
    const list = await get<ProjectList | { same: true }>("/api/projects" + (rev ? "?rev=" + rev : ""));
    first?.();
    if (!("same" in list)) shop.projects = list;
  } catch {
    // load() already says when the server is gone
  }
}

export async function loadCatalog() {
  shop.catalog = await get<CatalogColor[]>("/api/catalog").catch(() => []);
}

/** For buttons outside a card: does something, and says how it went. */
export async function attempt(action: () => Promise<string | void>) {
  try {
    const message = await action();
    if (message) toast(message);
  } catch (e) {
    toast(messageOf(e));
  }
}
