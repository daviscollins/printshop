// How an AMS that's part of its printer is laid out on the desk
import { listed, minutes } from "../lib/format";
import type { AmsUnit, AmsZone } from "../types";

const FEEDS = { main: "Main nozzle", auxiliary: "Aux nozzle", both: "Both nozzles", tool1: "Tool 1" };

/** What it feeds, on a printer where that differs. */
export const feedsOf = ({ feeds }: AmsUnit) => (feeds ? FEEDS[feeds] : "");

/** The air in it, a line for each zone: "Slots 6 and 8: 27%, 21 °C". */
export function airOf(unit: AmsUnit): string[] {
  const read = ({ humidity, temp, drying }: Pick<AmsZone, "humidity" | "temp" | "drying">) =>
    listed(
      humidity != null && `${Math.round(humidity)}%`,
      temp != null && `${Math.round(temp)} °C`,
      drying > 0 && `drying, ${minutes(drying)} left`,
    );
  const zones = zonesOf(unit).map(zone => ({ name: zone.name + ": ", says: read(zone) }));
  const all = [{ name: "", says: read(unit) }, ...zones].filter(({ says }) => says);
  return all.map(({ name, says }) => (name ? name + says : says[0].toUpperCase() + says.slice(1)));
}

/** Its slots by row, the one at the back first. A built-in one zigzags: even slots stand behind, between the odd ones. */
export function rowsOf(unit: AmsUnit): AmsUnit["slots"][] {
  if (!unit.built_in) return [unit.slots];
  return [unit.slots.filter(slot => slot.n % 2 === 0), unit.slots.filter(slot => slot.n % 2)];
}

/** What each zone is called: the smaller by its slots, and the rest as the others. */
export function zonesOf(unit: AmsUnit): (AmsZone & { name: string })[] {
  const zones = unit.zones ?? [];
  const most = Math.max(...zones.map(z => z.slots.length));
  const one = zones.filter(z => z.slots.length === most).length === 1;
  return zones.map(z => ({ ...z, name: one && z.slots.length === most ? "Other slots" : named(z.slots) }));
}

function named(slots: number[]): string {
  if (slots.length < 2) return `Slot ${slots.join("")}`;
  return `Slots ${slots.slice(0, -1).join(", ")} and ${slots.at(-1)}`;
}

/** Columns a unit's slots take on the minimal desk. */
export const columnsOf = ({ slots }: AmsUnit) => (slots.length > 4 ? 3 : slots.length > 1 ? 2 : 1);

/** Columns all of them share there, so that slots line up from one unit to the next. */
export function sharedColumns(units: AmsUnit[]) {
  const each = units.map(columnsOf);
  const widest = Math.max(1, ...each);
  const singles = each.filter(columns => columns === 1).length;
  return Math.min(3, widest === 1 ? Math.max(1, singles) : widest + (singles ? 1 : 0));
}
