import { minutes, plural } from "../lib/format";
import type { Care, CareTask, Printer } from "../types";

export const spanOf = (days: number): string =>
  days < 14 ? plural(days, "day") : days < 60 ? Math.round(days / 7) + " weeks" : Math.round(days / 30) + " months";

/** What's left, in words. */
function leftOf(left: number, unit: CareTask["unit"]) {
  if (unit === "prints") return plural(left, "print");
  return unit === "hours" ? plural(left, "hour") : spanOf(left);
}

export function dueOf(t: CareTask): string {
  if (t.left == null) return "When asked";
  return t.left <= 0 ? "Due now" : "in " + leftOf(t.left, t.unit);
}

/** This little left is soon. */
const SOON = { days: 7, prints: 2, hours: 24, asked: 0 };

export function lateOf(t: CareTask) {
  if (t.left == null) return "";
  return t.left <= 0 ? "due" : t.left <= SOON[t.unit] ? "soon" : "";
}

/** What one of each counts as, in days, to put them in order. */
const DAYS = { days: 1, prints: 2, hours: 0.25, asked: 1 };

/** Most urgent first, and last what waits until the printer asks. */
export function byUrgency(tasks: CareTask[]) {
  const weight = (t: CareTask) => (t.left == null ? Number.MAX_VALUE : t.left * DAYS[t.unit]);
  const waits = (t: CareTask) => Number(t.left == null || t.left > 0);
  return [...tasks].sort((x, y) => waits(x) - waits(y) || weight(x) - weight(y));
}

/** The hour meter: "0123.4" as digits, with the leading zeros and the tenths marked. */
export function odometer(hours: number) {
  const n = hours.toFixed(1).padStart(6, "0");
  return [...n].flatMap((digit, i) =>
    digit === "." ? [] : [{ digit, tenth: i === n.length - 1, zero: i < 3 && /^0*$/.test(n.slice(0, i + 1)) }],
  );
}

export function careStats(c: Care): { label: string; value: string }[] {
  const rows: [boolean, string, string][] = [
    [true, c.prints === 1 ? "print" : "prints", c.prints.toLocaleString()],
    [!!c.prints, "finished", Math.round((c.good / c.prints) * 100) + "%"],
    [!!c.kg, "filament used", c.kg.toFixed(c.kg >= 10 ? 0 : 1) + " kg"],
    [
      !!c.meters,
      "of filament, end to end",
      c.meters >= 1000 ? (c.meters / 1000).toFixed(1) + " km" : c.meters.toLocaleString() + " m",
    ],
    [true, "this month", c.month + " h"],
    [!!c.longest, "longest print", c.longest ? minutes(c.longest.mins).replace(" min", " m") : ""],
  ];
  return rows.filter(r => r[0]).map(([, label, value]) => ({ label, value }));
}

export function readings(p: Printer): [string, string][] {
  const l = p.live ?? {};
  const rows: [string, string][] = [];
  if (l.nozzle) rows.push(["Nozzle", l.nozzle + "°"]);
  if (l.main) rows.push(["Main nozzle", l.main + "°"]);
  if (l.auxiliary) rows.push(["Aux nozzle", l.auxiliary + "°"]);
  if (l.bed) rows.push(["Bed", l.bed + "°"]);
  if (l.chamber) rows.push(["Chamber", l.chamber + "°"]);
  if (l.wifi) rows.push([(l.wifi >= -60 ? "Strong" : l.wifi >= -72 ? "Good" : "Weak") + " Wi-Fi", l.wifi + " dBm"]);
  return rows;
}
