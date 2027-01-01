// Putting together what the server read from one or more files of an order.
import type { Look, PartKind, Surface } from "../types";
import { MATERIALS } from "../equipment/parts";
import type { PartLook } from "../equipment/PartArt.svelte";

/** One line of an order, as the server read it. */
export interface ReadItem extends Look {
  sku: string;
  color: string;
  /** What kind of accessory it is. Spools don't have one. */
  part?: PartKind;
  size?: string;
  refill?: boolean;
  /** Grams on the spool. */
  total?: number;
  qty: number;
  /** Something to check by hand, or "". */
  check: string;
  /** How many are in the library, and on the way. */
  have: number;
  coming: number;
}

/** What /api/order/read sends. Keep in step with parse() in orders.rs. */
export interface Reading {
  /** The order number, or "". */
  order: string;
  date: string;
  items: ReadItem[];
  /** Lines that look like filament but don't say which. */
  unsure: string[];
  /** When this order was imported already. `parts` is missing if that was before accessories were counted. */
  before?: { added: string; spools: number; parts?: number } | null;
}

export type Arrival = "ordered" | "sealed";

export interface OrderItem extends ReadItem {
  /** How many the order says. `qty` is how many to add. */
  read: number;
}

export interface Order {
  numbers: string[];
  date: string;
  items: OrderItem[];
  unsure: string[];
  before: Reading["before"];
  /** The spools were imported earlier, so only the accessories are new. */
  onlyParts: boolean;
}

/** Overlapping screenshots of one order show the same item twice, so it counts once. Different orders add up. */
export function combine(readings: Reading[]): Order {
  const numbers = [...new Set(readings.map(r => r.order).filter(Boolean))];
  const merged: { item: ReadItem; from: string[] }[] = [];
  for (const reading of readings) {
    // A screenshot without a number belongs to the only order there is
    const order = reading.order || (numbers.length === 1 ? numbers[0] : "");
    for (const item of reading.items) {
      const known = merged.find(
        m => m.item.sku === item.sku && m.item.refill === item.refill && m.item.total === item.total,
      );
      if (!known) merged.push({ item: { ...item }, from: [order] });
      else if (known.from.includes(order)) {
        known.item.qty = Math.max(known.item.qty, item.qty);
        known.item.check ||= "This was in more than one file, so it was counted once.";
      } else {
        known.item.qty += item.qty;
        known.from.push(order);
      }
    }
  }

  const before = readings.find(r => r.before)?.before;
  const onlyParts = !!before && before.parts === undefined && merged.some(({ item }) => item.part && item.qty);
  return {
    numbers,
    date: readings.find(r => r.date)?.date ?? "",
    unsure: readings.flatMap(r => r.unsure),
    before,
    onlyParts,
    items: merged.map(({ item }) => {
      const qty = onlyParts && !item.part ? 0 : item.qty;
      return { ...item, qty, read: qty };
    }),
  };
}

/** How many to add. If the order is here already, skip what the library has. */
export const quantityFor = (item: OrderItem, arrival: Arrival) =>
  arrival === "sealed" ? Math.max(0, item.read - item.have) : item.read;

/** Everything a drawing needs to know about an accessory in an order. */
export function partLook({ part, line, color, size }: ReadItem): PartLook {
  const words = `${line} ${color}`;
  const surfaces: [RegExp, Surface][] = [
    [/holo/i, "holographic"],
    [/textur/i, "textured"],
    [/smooth/i, "smooth"],
  ];
  return {
    kind: part ?? "other",
    name: line,
    detail: color,
    size,
    material: MATERIALS.find(m => m.toLowerCase() === color.toLowerCase()),
    for_thick: /2\.85/.test(words),
    surface: part === "plate" ? (surfaces.find(([pattern]) => pattern.test(words))?.[1] ?? "") : "",
  };
}
