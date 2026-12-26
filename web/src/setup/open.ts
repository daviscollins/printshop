import { get } from "../lib/api";
import { dialog } from "../lib/dialog.svelte";
import { attempt } from "../store.svelte";
import type { SetupView } from "../types";
import Wizard from "./Wizard.svelte";

export const openSetup = () => attempt(async () => dialog.open(Wizard, { setup: await get<SetupView>("/api/setup") }));
