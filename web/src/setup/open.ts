import { get } from "../lib/api";
import { dialog } from "../lib/dialog.svelte";
import { attempt, shop } from "../store.svelte";
import type { SetupView } from "../types";
import Wizard from "./Wizard.svelte";

/** Opens the wizard for a printer: the one at the desk in front unless another is given, or "new" to add one. */
export const openSetup = (printer = shop.data?.desk || "new") =>
  attempt(async () => dialog.open(Wizard, { setup: await get<SetupView>("/api/setup"), printer }));

/** Opens only the step about the Bambu account. */
export const openBambu = () =>
  attempt(async () => dialog.open(Wizard, { setup: await get<SetupView>("/api/setup"), only: "bambu" }));
