// The demo's stand-in for app/printshop/setup_wizard.py. It connects to nothing: certain made-up values play out
// what can go wrong, and anything else works.
import { isPrinter } from "../equipment/parts";
import { amsKind } from "../equipment/setup";
import { hotendsOf, modelOf, MODELS, plateBed, printerNamed } from "../lib/models";
import type { ModelId, Part, SetupView } from "../types";

const WRONG_CODE = "00000000";
const OFF_ADDRESS = "192.168.1.99";
const P1S_SERIAL = "01P00A000000000";

export const HINT = `This is a demo, so make anything up. To see what goes wrong: access code ${WRONG_CODE}, IP address ${OFF_ADDRESS} for a printer that's off, or serial number ${P1S_SERIAL} with the P2S picked for the wrong printer.`;

const blank = (id: string, fields: Pick<Part, "kind" | "name"> & Partial<Part>): Part => ({
  id,
  detail: "",
  size: "",
  material: "",
  surface: "",
  finish: "",
  qty: 1,
  low: null,
  state: "here",
  on: true,
  place: "",
  link: "",
  price: null,
  note: "",
  ...fields,
});

/** As Accessories.fit_hotends does it. */
export function fitHotends(parts: Part[], model: string, keep?: Part, before = "") {
  const room = modelOf(model)?.nozzles.length || 1;
  const age = (p: Part) => (p === keep ? Infinity : (p.on_at ?? 0));
  const on = parts.filter(p => p.kind === "nozzle" && p.on).sort((a, b) => age(b) - age(a));
  // Bambu prints with two nozzles of one size only
  const size = on.find(p => p.size)?.size ?? "";
  const fitting = on.filter(p => !p.size || p.size === size).slice(0, room);
  for (const p of on.filter(p => !fitting.includes(p)))
    Object.assign(p, { on: false, ...(before && before !== model && { was_on: before }) });
}

/** As Accessories.swap_printer does it: the other printer's things are kept, this one's are used or added. */
export function swapPrinter(parts: Part[], model: ModelId, before: ModelId | "" = "", used = new Set<ModelId>()) {
  const printers = parts.filter(p => isPrinter(p));
  for (const p of printers) if (printerNamed(p.name) !== model) p.on = false;
  const mine = printers.find(p => printerNamed(p.name) === model);
  if (mine) mine.on = true;
  else parts.push(blank(`printer-${model}`, { kind: "gear", name: `Bambu Lab ${model}` }));

  const fitted = parts.filter(p => p.kind === "plate" || p.kind === "nozzle");
  const group = hotendsOf(model);
  const shared = (p: Part) => p.kind === "nozzle" && (p.fits ?? "P2S") === group;
  if (before && before !== model)
    for (const p of fitted) if (p.on && !shared(p)) Object.assign(p, { on: false, was_on: before });
  for (const p of fitted)
    if ((p.was_on === model || (p.was_on && shared(p))) && p.state === "here" && p.qty)
      Object.assign(p, { on: true, was_on: undefined });
  fitHotends(parts, model, undefined, before);
  // AMS units the new printer can't take go to storage, and come back with the one they were on
  const units = parts.filter(p => p.kind === "gear" && !isPrinter(p));
  const takes = modelOf(model)!.ams;
  if (before && before !== model)
    for (const p of units) if (p.on && !takes.includes(p.name)) Object.assign(p, { on: false, was_on: before });
  for (const p of units) if (p.was_on === model && p.state === "here" && p.qty) p.on = true;
  const note = `Came with the ${model}.`;
  const material = modelOf(model)!.stockNozzle;
  // Only for a printer used for the first time
  const first = !used.has(model);
  if (before) used.add(before);
  used.add(model);
  if (!first) return;
  if (!parts.some(p => p.kind === "plate" && p.on))
    parts.push(
      blank(`plate-${model}`, {
        kind: "plate",
        name: "Textured PEI plate",
        surface: "textured",
        note,
        ...(plateBed(model) && { bed: plateBed(model) }),
      }),
    );
  if (!parts.some(p => p.kind === "nozzle" && p.on))
    parts.push(
      blank(`hotend-${model}`, {
        kind: "nozzle",
        name: "Hotend",
        size: "0.4",
        material,
        fits: group,
        note,
        qty: model === "X2D" ? 3 : 1,
      }),
    );
}

/** As maintenance.py: some jobs are for the boxed units, and some for a lite. */
export function demoJobs<T extends { id: string }>(jobs: T[], model: ModelId, ams: string): T[] {
  const others =
    ams === "AMS lite"
      ? ["dry", ...(modelOf(model)?.ams.includes("AMS lite") ? ["tubes"] : [])]
      : ["lite", "litetubes"];
  return jobs.filter(job => !others.includes(job.id));
}

/** What comes in this printer's box, apart from the printer, plate and hotend. */
export function boxSpares(parts: Part[], model: string): Part[] {
  const found = modelOf(model);
  const lite = parts.some(p => p.kind === "gear" && amsKind(p.name) === "AMS lite");
  const names = [...(found?.spares ?? []), ...((lite && found?.liteSpares) || [])];
  return [...new Set(names)]
    .filter(name => !parts.some(p => p.kind === "care" && p.name === name))
    .map(name => {
      const qty = names.filter(n => n === name).length;
      return blank(`box-${name}`, { kind: "care", name, qty, on: false, note: `Came with the ${model}.` });
    });
}

/** As Accessories.fit_to_printer does it. */
export function fitToPrinter(parts: Part[], part: Part, model: string) {
  if (part.kind === "plate" && part.on && model && (part.bed ?? "") !== plateBed(model)) part.on = false;
  const kind = part.kind === "gear" && part.on ? amsKind(part.name) : "";
  const takes = modelOf(model)?.ams;
  if (!kind || !takes) return;
  if (!takes.includes(kind)) part.on = false;
  else
    for (const p of parts)
      if (
        p !== part &&
        p.kind === "gear" &&
        amsKind(p.name) &&
        (amsKind(p.name) === "AMS lite") !== (kind === "AMS lite")
      )
        p.on = false;
}

/** As Accessories.pick_ams does it. */
export function pickAms(parts: Part[], ams: string) {
  // An HT stays beside another boxed unit, but never beside a lite
  for (const p of parts)
    if (p.kind === "gear" && !isPrinter(p) && (p.name !== "AMS HT" || ams === "AMS lite")) p.on = p.name === ams;
  const mine = parts.find(p => p.kind === "gear" && p.name === ams);
  if (mine) mine.on = true;
  else parts.push(blank(`ams-${ams}`, { kind: "gear", name: ams }));
}

export interface Answer {
  saved?: { model: ModelId; connection?: SetupView["connection"] } | false;
  connected?: boolean;
  problem?: string;
  mismatch?: ModelId;
}

export function connectPrinter(body: Record<string, any>): Answer {
  const picked = MODELS.find(m => m.id === body.model && m.offered);
  if (!picked) throw new Error("Pick your printer");
  const [ip, serial, code] = [body.ip, body.serial, body.code].map(value => String(value ?? "").trim());
  const model = picked.id;
  if (!ip && !serial && !code) return { saved: { model }, connected: false };
  const detected = MODELS.find(m => serial.toUpperCase().startsWith(m.serial))?.id;
  // The one that was found is saved, never the one picked in its place
  if (detected && detected !== model) return { saved: { model: detected }, connected: false, mismatch: detected };
  if (code === WRONG_CODE)
    return {
      saved: { model },
      connected: false,
      problem: "The printer rejected the access code. It changes if you refresh it on the printer's screen.",
    };
  if (ip === OFF_ADDRESS)
    return {
      saved: { model },
      connected: false,
      problem: `No answer from the printer at ${ip}. It may be off, or its IP address may have changed.`,
    };
  return { saved: { model, connection: { ip, serial: serial.toUpperCase(), has_code: true } }, connected: true };
}
