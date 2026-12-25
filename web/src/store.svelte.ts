// What the whole page shares: the latest data from the server, and which tab is open.
import { fromOldLink, tabUrl } from "./lib/address";
import { get, messageOf } from "./lib/api";
import { toast } from "./lib/toast.svelte";
import type { CatalogColor, ProjectList, State } from "./types";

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
  data = $state.raw<State | null>(null);
  /** The latest /api/projects. */
  projects = $state.raw<ProjectList | null>(null);
  /** Bambu's filament colors. */
  catalog = $state.raw<CatalogColor[]>([]);
  tab = $state(tabInUrl());
  /** The first load failed, so there's nothing to show. */
  unreachable = $state(false);

  showTab(tab: Tab) {
    this.tab = tab;
    history.replaceState(history.state, "", TAB_URLS[tab]);
  }
}

export const shop = new Shop();

export async function load() {
  try {
    shop.data = await get<State>("/api/state");
    shop.unreachable = false;
  } catch {
    if (shop.data) toast("Lost connection to printshop");
    else shop.unreachable = true;
  }
}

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
