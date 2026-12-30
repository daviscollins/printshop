// The demo's printers. Each has a desk, slots and a print of its own, and they share the parts and the spools.
import { modelOf } from "../lib/models";
import type { CareTask, ModelId, Part, SetupPrinter } from "../types";
import { boxSpares, pickAms, swapPrinter } from "./setup";

/** A print that's always running: it begins again when it's done. */
export interface DemoPrint {
  path: string;
  minutes: number;
  layers: number;
  /** How far along it was when the page was opened. */
  done: number;
  /** Which plate of the file it is, if it has several. */
  plate?: number;
}

export interface Place extends SetupPrinter {
  /** Which spool is in each slot. */
  slots: Record<string, string>;
  /** The slot that's printed from, or null without a print. */
  feeding: string | null;
  print: DemoPrint | null;
  /** What was in the slots before a printer with an AMS of its own was picked. */
  usual: Record<string, string> | null;
  /** The models that have had their stock parts. */
  used: Set<ModelId>;
  tasks: Partial<Record<ModelId, CareTask[]>>;
  /** The hours typed from its screen, for each model it was. */
  readings: Partial<Record<ModelId, { hours: number; at: number }>>;
  /** What it used when it was removed: {an accessory's id: how many}. */
  had: Record<string, number>;
  /** Added while looking around, so nothing was printed on it before. */
  isNew: boolean;
}

export const newPlace = (id: string): Place => ({
  id,
  name: "",
  model: "",
  ams: "",
  connection: null,
  slots: {},
  feeding: null,
  print: null,
  usual: null,
  used: new Set(),
  tasks: {},
  readings: {},
  had: {},
  isNew: true,
});

/** As PrinterFile.name_for: a second P2S is "P2S 2". */
export function nameFor(places: Place[], place: Place, model: ModelId) {
  const taken = places.filter(p => p !== place).map(p => p.name);
  let name: string = model;
  for (let n = 2; taken.includes(name); n++) name = `${model} ${n}`;
  return name;
}

/** As Setup.which: it's never guessed. */
export function placeFor(places: Place[], asked?: string): Place {
  const found = asked ? places.find(p => p.id === asked) : places[0];
  if (asked && !found) throw new Error("That printer is no longer set up");
  if (!asked && places.length > 1) throw new Error("Pick a printer");
  if (!found) throw new Error("Set up your printer first");
  return found;
}

const inUse = (part: Part, but = "") =>
  Object.entries(part.in_use ?? {}).reduce((sum, [id, n]) => sum + (id === but ? 0 : n), 0);

/** As in_use.trim: never more in use than there are, and the printer it was changed at has less first. */
export function trim(part: Part, id: string) {
  const uses = { ...part.in_use };
  for (const one of [id, ...Object.keys(uses)])
    while (uses[one] && Object.values(uses).reduce((a, b) => a + b, 0) > part.qty) uses[one]--;
  part.in_use = Object.fromEntries(Object.entries(uses).filter(([, n]) => n));
  part.on = inUse(part) > 0;
}

/** As Setup.put_away: what it used stays, and is remembered in case it's added again. */
export function putAway(parts: Part[], place: Place) {
  place.had = Object.fromEntries(parts.flatMap(p => (p.in_use?.[place.id] ? [[p.id, p.in_use[place.id]]] : [])));
  for (const p of parts) {
    const { [place.id]: _, ...others } = p.in_use ?? {};
    p.in_use = others;
    p.on = inUse(p) > 0;
  }
}

/** As Setup.id_for_new: it gets back what no other printer uses by now. */
export function takeBack(parts: Part[], places: Place[], place: Place) {
  for (const p of parts) {
    const count = Math.min(place.had[p.id] ?? 0, p.state === "here" ? p.qty - inUse(p) : 0);
    if (count > 0) Object.assign(p, { on: true, in_use: { ...p.in_use, [place.id]: count } });
  }
  const loaded = places.flatMap(p => Object.values(p.slots));
  place.slots = Object.fromEntries(Object.entries(place.slots).filter(([, id]) => !loaded.includes(id)));
  if (!place.slots[place.feeding ?? ""]) Object.assign(place, { print: null, feeding: null });
  if (places.some(p => p.name === place.name)) place.name = nameFor(places, place, place.model || "P2S");
}

/**
 * Has `change` see the parts as they are at one printer, where `on` means in use there, and keeps what it changed. The
 * last one of something that's put on here comes off the other printer.
 */
export function atPlace<T>(parts: Part[], id: string, change: () => T): T {
  for (const p of parts) p.on = !!p.in_use?.[id];
  try {
    return change();
  } finally {
    for (const p of parts) {
      const uses = { ...p.in_use };
      if (p.on) uses[id] ??= 1;
      else delete uses[id];
      for (const other of Object.keys(uses))
        if (other !== id && Object.values(uses).reduce((a, b) => a + b, 0) > p.qty) delete uses[other];
      p.in_use = uses;
      p.on = inUse(p) > 0;
    }
  }
}

/** Gives a place another model, with what's not in use at the others. */
export function swapAt(parts: Part[], place: Place, model: ModelId) {
  const free = parts.filter(p => inUse(p, place.id) < Math.max(1, p.qty));
  const known = free.length;
  swapPrinter(free, model, place.model, place.used);
  keepNew(parts, free.slice(known), place);
}

export function pickAmsAt(parts: Part[], place: Place, ams: string) {
  const free = parts.filter(p => inUse(p, place.id) < Math.max(1, p.qty));
  const known = free.length;
  // The demo plays an HT on an X2D's second nozzle, as a printer reporting one would add it
  if (modelOf(place.model)?.nozzles.length) pickAms(free, "AMS HT");
  pickAms(free, ams);
  keepNew(parts, free.slice(known), place);
}

/** Two of a kind may bring the same thing along, so its id can be taken. */
function keepNew(parts: Part[], added: Part[], place: Place) {
  for (const p of added) {
    if (parts.some(other => other.id === p.id)) p.id += `-${place.id}`;
    parts.push(p);
  }
}

export const spares = (parts: Part[], place: Place) => boxSpares(parts, place.model);
