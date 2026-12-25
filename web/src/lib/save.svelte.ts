import { tick } from "svelte";
import { messageOf } from "./api";
import { toast } from "./toast.svelte";

/** The error line of a card. Show it with <ErrorLine {saver} />. */
export class Saver {
  error = $state("");
  line = $state<HTMLElement>();

  /** Runs a change. Says `message` if it worked, and shows what went wrong if it didn't. */
  async run<T>(change: () => Promise<T>, message?: string): Promise<T | undefined> {
    try {
      const result = await change();
      this.error = "";
      if (message) toast(message);
      return result;
    } catch (e) {
      this.error = messageOf(e);
      await tick();
      // The card may have closed while this was on its way
      if (this.line?.isConnected) this.line.scrollIntoView({ block: "nearest" });
      else toast(this.error);
    }
  }
}
