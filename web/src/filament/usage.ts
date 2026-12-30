// Adding up the filament that was used: by month, and by color, material or project.
import type { Spool, Usage, UsageLine } from "../types";
import { fill as filament } from "./paint";

export const GROUPS = { color: "Color", material: "Material", project: "Project" };
export type Group = keyof typeof GROUPS;

/** Some grams of one filament. */
export interface Band {
  name: string;
  hex: string[];
  split?: boolean;
  grams: number;
}
export interface Sum {
  grams: number;
  cost: number;
  /** Grams that nobody gave a price for. */
  unpriced: number;
  /** Most used first, and what isn't known last. */
  bands: Band[];
}
export interface Row extends Sum {
  name: string;
  about: string;
}
export interface Month extends Sum {
  /** Like "2026-12". */
  id: string;
}

const UNKNOWN = "Unknown";
const NO_PROJECT = "No project";
const MOST_MONTHS = 24;

const isKnown = (line: UsageLine) => !!line.line || !!line.color;
const colorOf = (line: UsageLine) => (isKnown(line) ? line.color || line.line : UNKNOWN);
const kindOf = (line: UsageLine) => `${line.line}|${line.color || line.hex.join()}`;

export function sumOf(lines: UsageLine[]): Sum {
  const bands = new Map<string, Band>();
  let [grams, cost, unpriced] = [0, 0, 0];
  for (const line of lines) {
    const kind = kindOf(line);
    const band = bands.get(kind) ?? {
      name: colorOf(line),
      hex: isKnown(line) ? line.hex : [],
      split: line.split,
      grams: 0,
    };
    band.grams += line.grams;
    bands.set(kind, band);
    grams += line.grams;
    if (line.cost == null) unpriced += line.grams;
    else cost += line.cost;
  }
  return { grams, cost, unpriced, bands: [...bands.values()].sort(mostFirst) };
}

function mostFirst(a: { name: string; grams: number }, b: { name: string; grams: number }) {
  const last = (x: { name: string }) => Number(x.name === UNKNOWN || x.name === NO_PROJECT);
  return last(a) - last(b) || b.grams - a.grams;
}

/** The name of the project a print's file is in, and the folders that one sits in. */
function projectOf({ project }: UsageLine) {
  const at = project.lastIndexOf("/");
  return { name: project.slice(at + 1) || NO_PROJECT, group: project.slice(0, Math.max(0, at)) };
}

export function rowsBy(group: Group, lines: UsageLine[]): Row[] {
  const groups = new Map<string, UsageLine[]>();
  for (const line of lines) {
    const key = group === "color" ? kindOf(line) : group === "material" ? line.line : line.project;
    groups.set(key, [...(groups.get(key) ?? []), line]);
  }
  return [...groups.values()]
    .map(list => {
      const [first] = list;
      const name =
        group === "color" ? colorOf(first) : group === "material" ? first.line || UNKNOWN : projectOf(first).name;
      const about =
        group === "project" ? projectOf(first).group : group === "color" && first.line !== name ? first.line : "";
      return { name, about, ...sumOf(list) };
    })
    .sort(mostFirst);
}

/** What a spool went into, the latest first, and what of it isn't accounted for. */
export function pastOf(spool: Pick<Spool, "id" | "total" | "left" | "opened" | "finished">, usage: Usage | null) {
  const prints = new Map<string, { name: string; at: number; grams: number }>();
  for (const line of usage?.lines ?? []) {
    if (line.spool !== spool.id) continue;
    const name = line.project ? projectOf(line).name : line.name || (line.print ? "A print" : "Taken off by hand");
    const key = line.print || `${line.at}`;
    const use = prints.get(key) ?? { name, at: line.at, grams: 0 };
    use.grams += line.grams;
    prints.set(key, use);
  }
  const uses = [...prints.values()].sort((a, b) => b.at - a.at);
  const recorded = uses.reduce((sum, use) => sum + use.grams, 0);
  const lost = spool.total - spool.left - recorded;
  return {
    uses,
    recorded,
    /** Under half a gram is only rounding. */
    lost: lost >= 0.5 ? lost : 0,
    left: spool.left,
    wins: (usage?.wins ?? []).filter(win => win.spool === spool.id).length,
    days: spool.opened && spool.finished ? Math.max(1, daysBetween(spool.opened, spool.finished)) : 0,
  };
}

function daysBetween(from: string, to: string) {
  try {
    return Temporal.PlainDate.from(from).until(to).days;
  } catch {
    return 0; // library.json can be edited by hand
  }
}

/** The month where the reader is. */
export const monthOf = (seconds: number) =>
  Temporal.Instant.fromEpochMilliseconds(Math.round(seconds * 1000))
    .toZonedDateTimeISO(Temporal.Now.timeZoneId())
    .toPlainDate()
    .toPlainYearMonth()
    .toString();

/** Every month from the first print to this one, also those without any. */
export function months(lines: UsageLine[], now = Date.now() / 1000): Month[] {
  if (!lines.length) return [];
  const by = Map.groupBy(lines, line => monthOf(line.at));
  const list: Month[] = [];
  let month = Temporal.PlainYearMonth.from(monthOf(now));
  const first = Temporal.PlainYearMonth.from([...by.keys()].sort()[0]);
  while (list.length < MOST_MONTHS && Temporal.PlainYearMonth.compare(month, first) >= 0) {
    const id = month.toString();
    list.unshift({ id, ...sumOf(by.get(id) ?? []) });
    month = month.subtract({ months: 1 });
  }
  return list;
}

/** "Dec", or "December 2025" in full. */
export function monthName(id: string, full = false) {
  const date = Temporal.PlainYearMonth.from(id).toPlainDate({ day: 1 });
  const year = full && date.year !== Temporal.Now.plainDateISO().year ? "numeric" : undefined;
  return date.toLocaleString([], { month: full ? "long" : "short", year });
}

/** What the stylesheet paints a filament with. */
export const fill = (hex: string[], split?: boolean) => filament(hex, split) ?? "#a3aab4";
