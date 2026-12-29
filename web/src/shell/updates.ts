import { post } from "../lib/api";
import { dialog } from "../lib/dialog.svelte";
import { latest } from "../lib/updates";
import { attempt, load, shop } from "../store.svelte";
import Updates from "./Updates.svelte";

/** Shows what's new. From then on the footer doesn't mention that release any more. */
export const openUpdates = () =>
  attempt(async () => {
    const view = await latest(shop.data?.update?.progress);
    dialog.open(Updates, { view }, { onlyShows: true });
    const [newest] = view.releases;
    if (!newest) return;
    await post("/api/updates/seen", { version: newest.version });
    await load();
  });
