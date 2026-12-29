// The hours already on a printer, typed from its screen
import { post } from "../lib/api";
import { dialog } from "../lib/dialog.svelte";
import type { Saver } from "../lib/save.svelte";
import { toast } from "../lib/toast.svelte";
import { load } from "../store.svelte";
import type { PrinterDesk } from "../types";

/**
 * Saves the hours as they were typed, or clears them if there are none. Asks first when printshop knows of more.
 * Resolves once they're saved, refused or asked about, and calls `done` once they're saved.
 */
export async function saveHours(printer: PrinterDesk, typed: string, saver: Saver, done = () => {}, sure = false) {
  const reply = await saver.run(async () => {
    const reply = await post<{ saved: boolean; known?: number }>("/api/setup/printer/hours", {
      printer: printer.id,
      hours: typed,
      sure,
    });
    if (reply.saved) await load();
    return reply;
  });
  if (reply?.saved) {
    done();
    toast(typed.trim() ? "Saved" : "Cleared");
  } else if (reply)
    dialog.confirm(
      `printshop has counted ${reply.known} hours already.`,
      `Use ${typed.trim()}`,
      () => saveHours(printer, typed, saver, done, true),
      "Go back",
    );
}
