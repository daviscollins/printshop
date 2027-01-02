// The filter buttons of the Filament tab: what each one shows, and which others a press releases.
import type { Spool } from "../types";
import { isRefill, onHand, typeOf, type Stock } from "./spools";

// What's picked is a list of ids. A material's is its name after "type:".
const isMaterial = (id: string) => id.startsWith("type:");
/** A spool is only one of these at a time, so pressing one releases the others. */
const isState = (id: string) => id === "open" || id === "sealed" || id === "finished";
const isWay = (id: string) => id === "ordered";
/** Picked beside On the way when All is switched off, so that only those spools are shown. It has no button. */
const ONLY = "only";

/** Any of the picked materials will do, and the rest has to be true. Spools on the way are added, going only by material. */
function passes(s: Spool, picked: string[], stock: Stock) {
  const materials = picked.filter(isMaterial);
  if (materials.length && !materials.includes("type:" + typeOf(s))) return false;
  if (s.state === "ordered") return picked.includes("ordered");
  if (picked.includes(ONLY)) return false;
  const state = picked.find(isState);
  return (state ? s.state === state : onHand(s)) && (!picked.includes("low") || stock.isLow(s));
}

export function matches(s: Spool, picked: string[], words: string[], stock: Stock) {
  if (!passes(s, picked, stock)) return false;
  const text = [s.brand, s.line, s.type, s.color, s.place, s.note, s.loaded, s.state, isRefill(s) ? "refill" : ""]
    .join(" ")
    .toLowerCase();
  return words.every(w => text.includes(w));
}

/** The materials there are buttons for: those that are here, and those of other spools while these are shown. */
function materialsFor(spools: Spool[], picked: string[]) {
  const types = new Set(spools.filter(s => onHand(s) || picked.includes(s.state)).map(typeOf));
  return types.size > 1 ? [...types].sort().map(t => "type:" + t) : [];
}

/**
 * What's picked after a button is pressed. On the way is a switch of its own that no other button touches, and beside it All
 * can be switched off. Picks that would leave nothing to see are released, and no more of them than it takes.
 */
export function press(spools: Spool[], stock: Stock, picked: string[], id: string): string[] {
  const way = picked.filter(isWay);
  const rest = picked.filter(p => !isWay(p) && p !== ONLY);
  if (id === "all") return way.length && isAll(picked) ? [...way, ONLY] : way;
  /** As much of `first` and `second` as can stay, rather the first. */
  const settle = (must: string[], first: string[], second: string[], some = spools) =>
    [[...first, ...second], first, second]
      .map(keep => [...must, ...keep])
      .find(picks => some.some(s => passes(s, picks, stock))) ?? must;

  const isOff = picked.includes(id);
  const left = rest.filter(p => p !== id);
  const materials = left.filter(isMaterial);
  const state = left.filter(isState);
  const low = left.filter(p => p === "low");
  const narrowed = [...state, ...low];
  if (isWay(id)) return isOff ? settle([], materials, narrowed) : [...rest, id];
  if (isOff) return settle(way, materials, narrowed);

  // what was just pressed has to show something itself, not only what's on the way
  const here = spools.filter(s => s.state !== "ordered");
  const next = isMaterial(id)
    ? [...materials, ...settle([id, ...way], state, low)]
    : settle([id, ...way], materials, isState(id) ? low : state, here);

  // With every material picked, nothing is left out, which is what All says
  const isEvery = materialsFor(spools, next).every(m => next.includes(m));
  return isEvery ? next.filter(p => !isMaterial(p)) : next;
}

/** The buttons. The number on one is how many spools it shows, or would show once it's pressed. */
export function filtersFor(spools: Spool[], stock: Stock, picked: string[] = []): { id: string; label: string }[] {
  const counted = (id: string, label: string) => {
    const among = spools.filter(s => isWay(id) === (s.state === "ordered"));
    if (!among.some(s => passes(s, [id], stock))) return [];
    const then = picked.includes(id) ? picked : press(spools, stock, picked, id);
    return [{ id, label: `${label} (${among.filter(s => passes(s, then, stock)).length})` }];
  };
  return [
    { id: "all", label: "All" },
    ...materialsFor(spools, picked).map(id => ({ id, label: id.slice("type:".length) })),
    ...counted("low", "Running low"),
    ...counted("open", "Open"),
    ...counted("sealed", "Sealed"),
    ...counted("ordered", "On the way"),
    ...counted("finished", "Finished"),
  ];
}

/** Without what there's no button for any more, as when the last sealed spool was opened. */
export function stillOffered(spools: Spool[], stock: Stock, picked: string[]) {
  const ids = filtersFor(spools, stock, picked).map(f => f.id);
  return picked.filter(id => ids.includes(id) || (id === ONLY && ids.includes("ordered")));
}

/** All is lit when nothing but On the way is picked, unless it was switched off. */
export const isAll = (picked: string[]) => picked.every(isWay);
