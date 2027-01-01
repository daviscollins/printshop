import { listed, minutes } from "../lib/format";
import { modelOf as printerModel } from "../lib/models";
import type { AmsUnit, Job, Part, Printer } from "../types";
import { isPrinter, spareOf } from "./parts";

export interface AmsOnDesk {
  part: Part;
  key: string;
  /** An AMS HT, which holds one spool. */
  ht: boolean;
  /** An AMS lite, the open stand. */
  lite: boolean;
  /** What the printer reports for it, if it does. */
  unit: AmsUnit | null;
}

/** Which AMS it is by its name, or "" if the name doesn't say. Like `ams_named` in parts/in_use.rs. */
export function amsKind(name: string): string {
  const specific = /\bAMS\s?(2\s?Pro|HT|lite)\b/i.exec(name)?.[1][0].toLowerCase();
  if (specific) return { 2: "AMS 2 Pro", h: "AMS HT", l: "AMS lite" }[specific] ?? "";
  return /^\s*(bambu(\s+lab)?\s+)?AMS\s*$/i.test(name) ? "AMS" : "";
}

/** Whether an accessory is an AMS the printer can't take. It's kept in storage, whatever is asked. */
export function misfits(kind: string, name: string, model: string | undefined): boolean {
  const ams = kind === "gear" ? amsKind(name) : "";
  const takes = printerModel(model ?? "")?.ams;
  return !!ams && !!takes && !takes.includes(ams);
}

/** Takes the reported unit that is this model, or else one that could be. */
function take(units: AmsUnit[], model: string): AmsUnit | null {
  const exact = units.findIndex(u => u.model === model);
  const index = exact >= 0 ? exact : units.findIndex(u => !u.model || !model);
  return index >= 0 ? units.splice(index, 1)[0] : null;
}

/** Whether other printers use all there is of it. */
const isElsewhere = (p: Part) => !p.on && p.qty > 0 && !!p.others?.length && !spareOf(p);

/** Each one of an AMS, at most four: those this printer uses, then those in storage. */
function eachOf(p: Part) {
  const inUse = p.on ? (p.used ?? p.qty) : 0;
  const count = p.used == null || p.state !== "here" ? p.qty : inUse + spareOf(p);
  return Array.from({ length: Math.max(1, Math.min(4, count)) }, (_, i) => ({
    part: p.on && i >= inUse && p.qty ? { ...p, on: false } : p,
    key: `${p.id}-${i}`,
  }));
}

/** Decides what stands where. The desk has what's in use; everything else that's owned or coming is in storage. */
export function arrange(parts: Part[], printer: Printer, model = "") {
  // Wishes are on the pegboard, and what other printers use is at their desks
  const gear = parts.filter(p => p.kind === "gear" && p.state !== "wishlist" && !isElsewhere(p));
  const here = gear.filter(p => isPrinter(p) && p.state === "here");
  // One that isn't set up only stands on the desk if a printer is connected all the same
  const main = here.find(p => p.on) ?? (printer.status === "off" ? undefined : here[0]);

  // Match the units the printer reports to the ones in the inventory, the ones in use first
  // The one that's part of the printer is drawn on it, and is never in the inventory
  const own = (printer.units ?? []).find(u => u.built_in) ?? null;
  const big = (printer.units ?? []).filter(u => !u.built_in && !/HT/.test(u.name));
  const ht = (printer.units ?? []).filter(u => /HT/.test(u.name));
  const units: AmsOnDesk[] = gear
    .filter(p => !isPrinter(p))
    .flatMap(eachOf)
    .sort((a, b) => Number(b.part.on) - Number(a.part.on))
    .map(x => {
      const isHt = /\bHT\b/i.test(x.part.name);
      const usable = x.part.state === "here" && x.part.qty > 0;
      return {
        ...x,
        ht: isHt,
        lite: /\blite\b/i.test(x.part.name),
        unit: usable ? take(isHt ? ht : big, amsKind(x.part.name)) : null,
      };
    });

  // Some printers have no top to put one on, and a lite stands by itself
  const carries = printerModel(model)?.amsOnTop !== false;
  const top =
    units.find(x => carries && !x.ht && !x.lite && (x.part.on || x.unit) && x.part.state === "here" && x.part.qty) ??
    null;
  const inUse = (x: AmsOnDesk) => x.part.state === "here" && x.part.qty > 0 && (x.part.on || !!x.unit);
  return {
    /** Nothing to draw: no gear, and no printer connected. */
    empty: !gear.length && printer.status === "off",
    main,
    own,
    top,
    rest: units.filter(x => x !== top && inUse(x)),
    stored: {
      printers: gear.filter(p => isPrinter(p) && p !== main),
      ams: units.filter(x => !inUse(x)),
    },
  };
}

/** The positions in a rack that have a tool, by the printer, or else by the inventory. */
export const fittedTools = (parts: Part[], { tools = [] }: Printer): number[] =>
  tools.some(t => t.state !== "unknown")
    ? tools.filter(t => t.state === "head" || t.state === "rack").map(t => t.n)
    : parts.flatMap(p => (p.kind === "tool" && p.on && p.position ? [p.position] : []));

/**
 * What stands beside the printer, for how far the hour meter and the clipboard move over: an AMS HT or two, an AMS
 * lite, or a second big AMS. With more than that they don't fit above the desk.
 */
export function besideOf({ rest }: Pick<ReturnType<typeof arrange>, "rest">) {
  if (!rest.length) return "";
  if (rest.every(x => x.ht)) return rest.length === 1 ? "ht ht1" : rest.length === 2 ? "ht ht2" : null;
  return rest.length > 1 ? null : rest[0].lite ? "wide lt" : "wide big";
}

/** How wide the page has to be for the hour meter and the clipboard to both hang above the desk. */
export function wallFrom(desk: Parameters<typeof besideOf>[0]): number {
  const beside = besideOf(desk);
  return beside === null
    ? Infinity
    : { "": 840, "ht ht1": 840, "ht ht2": 946, "wide lt": 1040, "wide big": 1064 }[beside];
}

export function jobText(job: Job | null | undefined, online: boolean): string {
  if (!job) return online ? "Ready" : "Not connected";
  const doing = job.preparing
    ? "Getting ready"
    : job.paused
      ? "Paused"
      : job.layers > 1
        ? `Layer ${job.layer} of ${job.layers}`
        : "Printing";
  return doing + (job.mins ? `, ${minutes(job.mins)} left` : "");
}

export const airText = (u: AmsUnit | null): string =>
  u
    ? listed(
        u.humidity != null && Math.round(u.humidity) + "% humidity",
        u.temp != null && Math.round(u.temp) + "°C",
        u.drying > 0 && `drying, ${minutes(u.drying)} left`,
      )
    : "";
