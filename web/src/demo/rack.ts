// The demo's H3C and P3C: their own AMS, their tools, and a print that changes them.
import { modelOf } from "../lib/models";
import type { AmsUnit, ModelId, Slot, Tool } from "../types";
import { NEXT_SLOT, PRINT_SLOT } from "./data";

export const isTower = (model: string) => !!modelOf(model)?.tools;
/** The number the printer gives its own AMS. */
const own = (model: string) => (model === "P3C" ? 33 : 32);

/** The slot of this printer that stands for one of the first AMS's: "0-1" is "32-1" on an H3C. */
export const slotOn = (model: string, slot: string) =>
  isTower(model) && slot.startsWith("0-") ? `${own(model)}-${slot.slice(2)}` : slot;

/** What's in the slots of a tower: what was in the first AMS, then these. The last ones stay empty. */
export function fillTower(model: string, first: Record<string, string>, more: string[]): Record<string, string> {
  const filled: Record<string, string> = {};
  const count = modelOf(model)!.tools;
  const spools = [
    ...Object.keys(first)
      .filter(slot => slot.startsWith("0-"))
      .sort()
      .map(slot => first[slot]),
    ...more,
  ];
  for (const [i, id] of spools.slice(0, count - 2).entries()) filled[`${own(model)}-${i}`] = id;
  if (first["128-0"]) filled["128-0"] = first["128-0"];
  return filled;
}

export function ownAms(model: string, tray: (unit: number, n: number) => Slot): AmsUnit {
  const count = modelOf(model)!.tools;
  const slots = Array.from({ length: count }, (_, n) => tray(own(model), n));
  const base = { id: String(own(model)), name: "AMS", model: modelOf(model)!.ownAms, built_in: true, slots };
  if (model === "P3C") return { ...base, humidity: 19, temp: 31, drying: 0 };
  // An H3C can dry two of its slots by themselves
  const dryer = [6, 8];
  const rest = slots.map(s => s.n).filter(n => !dryer.includes(n));
  return {
    ...base,
    humidity: null,
    temp: null,
    drying: 0,
    zones: [
      { slots: dryer, humidity: 9, temp: 55, drying: 140 },
      { slots: rest, humidity: 21, temp: 31, drying: 0 },
    ],
  };
}

const STAY = 40;
const CHANGE = 4;

/** Which slot is printed from after so many seconds, or null while the printer changes tools. */
export function printingFrom(slot: string | null, seconds: number): string | null {
  if (slot !== PRINT_SLOT) return slot; // the other scenes are about one spool
  const at = seconds % (2 * STAY);
  if (at % STAY >= STAY - CHANGE) return null;
  return at < STAY ? PRINT_SLOT : NEXT_SLOT;
}

/** How many tools come in the box, which are the ones fitted. */
export const toolsIn = (model: ModelId) => (model === "P3C" ? 5 : 9);

export function demoTools(model: ModelId, slots: Slot[], printing: string | null, fitted: number[]): Tool[] {
  const there = new Set(fitted);
  return slots.map((slot, i) => {
    const active = slot.id === printing;
    const state = !there.has(slot.n) ? "empty" : active ? "head" : "rack";
    return {
      n: slot.n,
      state,
      printing: active,
      kind: state === "empty" ? "" : "print",
      size: state === "empty" ? "" : "0.4",
      made: state === "empty" ? "" : "hardened steel",
      flow: "",
      thick: model === "H3C" && slot.n === 8,
      temp: state === "empty" ? null : active ? 220 : 31 + (i % 3),
      hours: state === "empty" ? null : HOURS[i],
      from: active ? slot.id : "",
      outside: null,
    };
  });
}

export const HOURS = [38, 61, 44, 12, 7, 19, 3, 0, 5];
