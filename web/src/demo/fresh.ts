// The demo's fresh start: the page as it is right after installing. Only the demo build has this.
import { post } from "../lib/api";
import { dialog } from "../lib/dialog.svelte";
import { openSetup } from "../setup/open";
import { load, loadProjects } from "../store.svelte";

export async function freshStart() {
  dialog.close();
  await post("/api/demo/fresh");
  await Promise.all([load(), loadProjects()]);
  dispatchEvent(new Event("demo-fresh"));
  await openSetup();
}
