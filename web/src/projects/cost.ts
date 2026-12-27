import type { PrintRun, Settings, Spool } from "../types";

/** What the filament in a print cost, or null if that's off or a price is missing. */
export function costOf(run: PrintRun, spools: Spool[], settings: Pick<Settings, "cost" | "kg_price">): number | null {
  const used = Object.entries(run.used ?? {});
  if (!settings.cost || !used.length) return null;
  let cost = 0;
  for (const [id, grams] of used) {
    const spool = spools.find(s => s.id === id);
    const perGram =
      spool?.price != null && spool.total
        ? spool.price / spool.total
        : settings.kg_price != null
          ? settings.kg_price / 1000
          : null;
    if (perGram === null) return null;
    cost += grams * perGram;
  }
  return cost;
}

export const money = (amount: number) => (amount > 0 && amount < 0.01 ? "under $0.01" : `$${amount.toFixed(2)}`);
