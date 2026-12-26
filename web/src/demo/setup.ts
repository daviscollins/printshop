// The demo's stand-in for app/printshop/setup_wizard.py. It connects to nothing: certain made-up values play out
// what can go wrong, and anything else works.
import { MODELS } from "../lib/models";
import type { ModelId, SetupView } from "../types";

const WRONG_CODE = "00000000";
const OFF_ADDRESS = "192.168.1.99";
const OTHER_SERIAL = "01P00A000000000"; // a P1S's

export const HINT = `This is a demo, so make anything up. To see what goes wrong: access code ${WRONG_CODE}, IP address ${OFF_ADDRESS} for a printer that's off, or serial number ${OTHER_SERIAL} for the wrong printer.`;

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
  if (serial.toUpperCase().startsWith("01P") && model !== "P1S") {
    const other = MODELS.find(m => m.id === "P1S")!;
    if (other.offered) return { saved: false, mismatch: other.id };
    throw new Error("That serial number is another printer. printshop supports only the P2S so far.");
  }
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
