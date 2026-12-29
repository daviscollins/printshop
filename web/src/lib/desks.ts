// A desk for each printer. The server sends them all, and the page shows one: sitAt() puts that printer's things where
// everything that's about "the printer" reads them, so the top of the page and the Equipment tab can't differ.
import type { Care, Part, PrinterDesk, ServerState, State } from "../types";

const NO_CARE: Care = {
  hours: 0,
  reading: null,
  prints: 0,
  good: 0,
  kg: 0,
  meters: 0,
  month: 0,
  longest: null,
  since: null,
  account: false,
  tasks: [],
  codes: [],
};
const NO_DESK = { id: "", name: "", model: "", printer: { status: "off" }, last: null, care: NO_CARE } as const;

/** The state as it is at one desk: `wanted`, or the first if that printer is gone. */
export function sitAt(sent: ServerState, wanted: string | null): State {
  const at = sent.printers.find(p => p.id === wanted) ?? sent.printers[0] ?? NO_DESK;
  const { id: desk, model, printer, care, found } = at;
  const parts =
    sent.printers.length > 1 || sent.parts.some(p => p.in_use)
      ? sent.parts.map(p => partAt(p, desk, sent.printers))
      : sent.parts;
  return { ...sent, parts, desk, model, printer, care, found };
}

/** An accessory as it is at one desk. What was put on before there were several printers is on the first. */
function partAt(part: Part, desk: string, all: PrinterDesk[]): Part {
  const every = part.kind === "gear" && /\bams\b/i.test(part.name) ? Math.max(1, part.qty) : 1;
  const uses = part.on ? (part.in_use ?? { [all[0]?.id ?? ""]: every }) : {};
  const others = all.filter(p => p.id !== desk && uses[p.id]).map(p => ({ name: p.name, count: uses[p.id] }));
  // Without `in_use`, whether one hotend fills both of two nozzles is worked out where it's shown
  const used = part.on && !part.in_use && part.kind === "nozzle" ? undefined : (uses[desk] ?? 0);
  return { ...part, on: !!uses[desk], used, others };
}

/** How long the tray goes on saying how a print ended. */
const TOLD_FOR = 12 * 3600;

/** What the tray says of a printer, and the same in full for a screen reader. `now` is in seconds. */
export function statusOf({ printer, last }: PrinterDesk, now: number): { short: string; full: string } {
  const plain = (short: string) => ({ short, full: short.toLowerCase() });
  if (printer.status !== "online") return plain("Offline");
  const { job } = printer;
  if (job) {
    const pct = `${Math.round(job.pct)}%`;
    return job.paused ? { short: "Paused", full: `paused at ${pct}` } : { short: pct, full: `printing, ${pct}` };
  }
  if (last && now - last.ended < TOLD_FOR) {
    if (last.result === "finished") return { short: "Finished", full: "print finished" };
    if (last.result === "stopped") return { short: "Stopped", full: "print stopped" };
  }
  return plain("Ready");
}

/** The print for the browser tab: the one at this desk, or else one at another. */
export function jobToTell(state: State | null) {
  const jobOf = ({ status, job }: State["printer"]) => (status === "online" && job) || null;
  return state && (jobOf(state.printer) ?? state.printers.map(p => jobOf(p.printer)).find(Boolean) ?? null);
}

/** The printers that had a print before and are here without one now, so it ended. */
export const endedOf = (before: ReadonlySet<string>, printers: PrinterDesk[]) =>
  printers.filter(p => p.printer.status === "online" && !p.printer.job && before.has(p.id)).map(p => p.id);
