// Taking a spool off the shelf to look at it, and putting it back.
import { GUEST } from "../lib/browser";
import { dialog } from "../lib/dialog.svelte";
import { morph } from "../lib/morph";
import { toast } from "../lib/toast.svelte";
import type { Spool } from "../types";
import SpoolCard from "./SpoolCard.svelte";
import SpoolFacts from "./SpoolFacts.svelte";

/** Spools the shelf draws differently: the one that's in the open card, and the one that was just put back. */
export const shelf = $state<{ lifted: string | null; landing: string | null }>({ lifted: null, landing: null });

function putBack(id: string) {
  shelf.lifted = null;
  shelf.landing = id;
  setTimeout(() => {
    if (shelf.landing === id) shelf.landing = null;
  }, 600);
}

export function pickUp(spool: Spool) {
  if (dialog.dirty && dialog.isOpen) return toast("Save or cancel the open spool first");
  const picture = document.querySelector<HTMLElement>(`#lib .item[data-id="${spool.id}"] .pic`);
  morph(
    picture,
    () => document.querySelector("#pv"),
    () => {
      dialog.open(
        GUEST ? SpoolFacts : SpoolCard,
        { spool },
        { onclose: () => putBack(spool.id), beside: picture?.closest<HTMLElement>(".item") },
      );
      shelf.lifted = spool.id;
    },
  );
}

export const addSpool = (from?: Partial<Spool>) => dialog.open(SpoolCard, { from });
