// The demo's stand-in for app/printshop/setup_wizard.py. It connects to nothing: certain made-up values play out
// what can go wrong, and anything else works.
import { isPrinter } from "../equipment/parts";
import { MODELS } from "../lib/models";
import type { ModelId, Part, SetupView } from "../types";

const WRONG_CODE = "00000000";
const OFF_ADDRESS = "192.168.1.99";
const P1S_SERIAL = "01P00A000000000";

export const HINT = `This is a demo, so make anything up. To see what goes wrong: access code ${WRONG_CODE}, IP address ${OFF_ADDRESS} for a printer that's off, or serial number ${P1S_SERIAL} with the P2S picked for the wrong printer.`;

/** As Accessories.swap_printer does it: the other printer is kept and not in use, this one is used or added. */
export function swapPrinter(parts: Part[], model: ModelId) {
  const printers = parts.filter(p => isPrinter(p));
  for (const p of printers) if (!p.name.includes(model)) p.on = false;
  const mine = printers.find(p => p.name.includes(model));
  if (mine) mine.on = true;
  else
    parts.push({
      id: `printer-${model}`,
      kind: "gear",
      name: `Bambu Lab ${model}`,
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
    });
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
  const start = serial.toUpperCase().slice(0, 3);
  const detected = start === "01P" ? "P1S" : start === "22E" ? "P2S" : undefined;
  if (detected && detected !== model) return { saved: false, mismatch: detected };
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
