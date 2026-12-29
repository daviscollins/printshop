import { get, post } from "../lib/api";
import { dialog } from "../lib/dialog.svelte";
import { attempt, load } from "../store.svelte";
import type { UpdatesView } from "../types";
import Updates from "./Updates.svelte";

/** Shows what's new. From then on the footer doesn't mention that release any more. */
export const openUpdates = () =>
  attempt(async () => {
    const view = await get<UpdatesView>("/api/updates");
    dialog.open(Updates, { view });
    const [newest] = view.releases;
    if (!newest) return;
    await post("/api/updates/seen", { version: newest.version });
    await load();
  });
