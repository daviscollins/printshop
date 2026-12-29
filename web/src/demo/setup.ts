// The demo's stand-in for app/printshop/setup_wizard.py. It connects to nothing: certain made-up values play out
// what can go wrong, and anything else works.
import { isPrinter } from "../equipment/parts";
import { amsKind } from "../equipment/setup";
import { hotendsOf, modelOf, MODELS, plateBed, printerNamed } from "../lib/models";
import { HOURS, toolsIn } from "./rack";
import type { ModelId, Part, SetupPrinter } from "../types";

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
  // With a rack of tools, a hotend is only on as part of one
  const room = modelOf(model)?.tools ? 0 : modelOf(model)?.nozzles.length || 1;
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

  const fitted = parts.filter(p => ["plate", "nozzle", "tool"].includes(p.kind));
  const group = hotendsOf(model);
  const shared = (p: Part) => p.kind === "nozzle" && (p.fits ?? "P2S") === group;
  if (before && before !== model)
    for (const p of fitted) if (p.on && !shared(p)) Object.assign(p, { on: false, was_on: before });
  for (const p of fitted)
    if ((p.was_on === model || (p.was_on && shared(p))) && p.state === "here" && p.qty)
      Object.assign(p, { on: true, was_on: undefined });
  forgetHours(parts);
  fitHotends(parts, model, undefined, before);
  // AMS units the new printer can't take go to storage, and come back with the one they were on
  const units = parts.filter(p => p.kind === "gear" && !isPrinter(p));
  // One with an AMS of its own doesn't need them, but an HT is still plugged in
  const takes = modelOf(model)!.ownAms ? ["AMS HT"] : modelOf(model)!.ams;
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
  if (modelOf(model)!.tools)
    for (let position = 1; position <= toolsIn(model); position++)
      parts.push(
        blank(`tool-${model}-${position}`, {
          kind: "tool",
          name: "PrintTool",
          size: "0.4",
          material,
          fits: model,
          note,
          position,
          for_thick: model === "H3C" && position === 8,
          hours: HOURS[position - 1],
        }),
      );
  else if (!parts.some(p => p.kind === "nozzle" && p.on))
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

/** What the printer would say of a tool that's back in the rack. */
const counted = new Map<string, number>();

/** As tool_items.forget_hours. The H3C here gives its tools serial numbers and the P3C doesn't, to show both. */
export function forgetHours(parts: Part[]) {
  for (const p of parts) {
    if (p.kind !== "tool" || p.fits !== "P3C") continue;
    if (p.on) p.hours ??= counted.get(p.id);
    else if (p.hours != null) {
      counted.set(p.id, p.hours);
      delete p.hours;
    }
  }
}

/** As Accessories.place_tool does it. */
export function placeTool(parts: Part[], tool: Part, model: string, chosen: boolean) {
  tool.qty = 1;
  tool.fits ??= model as ModelId;
  tool.on = tool.on && tool.fits === model;
  if (!tool.on) return void delete tool.position;
  const count = modelOf(model)!.tools;
  const at = (position?: number) =>
    parts.find(p => p.id !== tool.id && p.on && p.kind === "tool" && p.position === position);
  const other = at(tool.position);
  if (tool.position && (chosen || !other)) {
    if (other) Object.assign(other, { on: false, position: undefined });
    return;
  }
  tool.position = Array.from({ length: count }, (_, i) => i + 1).find(position => !at(position));
  if (!tool.position) throw new Error(`All ${count} slots are taken. Pick the one it goes in.`);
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
  saved?: { model: ModelId; connection?: SetupPrinter["connection"] } | false;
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
  const detected = MODELS.find(m => m.offered && serial.toUpperCase().startsWith(m.serial))?.id;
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

/** As maintenance.parse_hours. */
export function parseHours(typed: string) {
  const given = typed.trim().replace(/\s*(h|hours?)$/i, "");
  if (/^\d{1,3}([.,]\d{3})+$/.test(given)) throw new Error("Leave out the comma or point between thousands, like 1234");
  const plain = /^(\d+|\d{1,3}([\s'’]\d{3})+)([.,]\d{1,2})?$/;
  const grouped = /^\d{1,3}((,\d{3})+\.|(\.\d{3})+,)\d{1,2}$/;
  if (!plain.test(given) && !grouped.test(given)) throw new Error("Enter a number, like 968");
  const [, whole, decimals = "0"] = /^(.*?)(?:[.,](\d{1,2}))?$/.exec(given.replace(/[\s'’]/g, ""))!;
  const hours = Number(`${whole.replace(/[.,]/g, "")}.${decimals}`);
  if (hours > 100000) throw new Error("That's too many hours");
  return hours;
}
