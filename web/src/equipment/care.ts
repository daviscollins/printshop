import { minutes, plural } from "../lib/format";
import type { Care, CareTask, Printer } from "../types";

export const spanOf = (days: number): string =>
  days < 14 ? plural(days, "day") : days < 60 ? Math.round(days / 7) + " weeks" : Math.round(days / 30) + " months";

export const dueOf = (t: CareTask): string =>
  t.left <= 0 ? "Due now" : "in " + (t.unit === "prints" ? plural(t.left, "print") : spanOf(t.left));

export const lateOf = (t: CareTask) => (t.left <= 0 ? "due" : t.left <= (t.unit === "prints" ? 2 : 7) ? "soon" : "");

/** Most urgent first. A print counts as about two days. */
export function byUrgency(tasks: CareTask[]) {
  const weight = (t: CareTask) => (t.unit === "prints" ? t.left * 2 : t.left);
  return [...tasks].sort((x, y) => Number(x.left > 0) - Number(y.left > 0) || weight(x) - weight(y));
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
