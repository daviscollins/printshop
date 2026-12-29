import { expect, test } from "vitest";
import type { Job, Part, PrinterDesk, ServerState } from "../types";
import { endedOf, jobToTell, sitAt, statusOf } from "./desks";

const NOW = 1_800_000_000;
const job = (pct: number, more: Partial<Job> = {}): Job => ({
  name: `at ${pct}`,
  pct,
  mins: 5,
  paused: false,
  preparing: false,
  layer: 1,
  layers: 2,
  ...more,
});
const desk = (id: string, more: Partial<PrinterDesk> = {}): PrinterDesk => ({
  id,
  name: id,
  model: "P2S",
  printer: { status: "online", job: null },
  last: null,
  care: null,
  ...more,
});
const sent = (...printers: PrinterDesk[]) => ({ rev: 1, spools: [], parts: [], printers }) as unknown as ServerState;

test("with one printer the page gets what it always read", () => {
  const only = desk("first", { found: "X2D" });
  const state = sitAt(sent(only), null);
  expect([state.desk, state.model, state.found]).toEqual(["first", "P2S", "X2D"]);
  expect(state.printer).toBe(only.printer);
});

test("the desk that was used last, or the first when that printer is gone", () => {
  const two = sent(desk("first"), desk("b2", { model: "A1" }));
  expect([sitAt(two, "b2").model, sitAt(two, "gone").desk, sitAt(two, null).desk]).toEqual(["A1", "first", "first"]);
});

test("no printer is no model, and off", () => {
  const { desk, model, printer, care } = sitAt(sent(), "first");
  expect([desk, model, printer, care?.tasks]).toEqual(["", "", { status: "off" }, []]);
});

test("each desk has on it what its own printer uses", () => {
  const parts = [
    { id: "old", on: true },
    { id: "both", on: true, in_use: { first: 1, b2: 1 } },
    { id: "b", on: true, in_use: { b2: 1 } },
  ];
  const state = { ...sent(desk("first"), desk("b2")), parts: parts as unknown as Part[] };
  const on = (id: string) =>
    sitAt(state, id)
      .parts.filter(p => p.on)
      .map(p => p.id);
  expect([on("first"), on("b2")]).toEqual([
    ["old", "both"],
    ["both", "b"],
  ]);
});

test("what the tray says of a printer", () => {
  const online = (more: object) => ({ status: "online", job: null, ...more });
  const ended = (result: "finished" | "stopped" | "unknown", hours: number) => ({
    last: { result, ended: NOW - hours * 3600 },
  });
  const cases: [Partial<PrinterDesk>, string, string][] = [
    [{ printer: online({ job: job(33.6) }) }, "34%", "printing, 34%"],
    [{ printer: online({ job: job(34, { paused: true }) }) }, "Paused", "paused at 34%"],
    [{ printer: online({ job: job(1) }), ...ended("stopped", 1) }, "1%", "printing, 1%"],
    [ended("finished", 11.9), "Finished", "print finished"],
    [ended("stopped", 1), "Stopped", "print stopped"],
    [ended("finished", 12.1), "Ready", "ready"],
    [ended("unknown", 1), "Ready", "ready"],
    [{}, "Ready", "ready"],
    ...["off", "connecting", "offline", "error"].map(
      status =>
        [{ printer: { status }, ...ended("finished", 1) }, "Offline", "offline"] as [
          Partial<PrinterDesk>,
          string,
          string,
        ],
    ),
  ];
  for (const [about, short, full] of cases) expect(statusOf(desk("first", about), NOW)).toEqual({ short, full });
});

test("the browser tab tells of the desk's own print first, then of another's", () => {
  const printing = (id: string, pct: number, status = "online") => desk(id, { printer: { status, job: job(pct) } });
  const told = (state: ServerState, at: string) => jobToTell(sitAt(state, at))?.pct;
  expect(told(sent(printing("first", 10), printing("b2", 20)), "b2")).toBe(20);
  expect(told(sent(desk("first"), printing("b2", 20)), "first")).toBe(20);
  expect(told(sent(desk("first"), printing("b2", 20, "offline")), "first")).toBeUndefined();
  expect(endedOf(new Set(["first", "b2"]), [desk("first"), printing("b2", 20)])).toEqual(["first"]);
});

test("an accessory says how many this desk uses and which others do", () => {
  const parts = [
    { id: "ams", kind: "gear", name: "AMS 2 Pro", qty: 2, on: true },
    { id: "plate", kind: "plate", name: "Smooth PEI plate", qty: 2, on: true, in_use: { first: 1, b2: 1 } },
  ];
  const state = { ...sent(desk("first"), desk("b2", { name: "Attic" })), parts: parts as unknown as Part[] };
  const at = (id: string) =>
    sitAt(state, id).parts.map(p => [p.on, p.used, p.others?.map(o => `${o.count} ${o.name}`)]);
  expect(at("first")).toEqual([
    [true, 2, []],
    [true, 1, ["1 Attic"]],
  ]);
  expect(at("b2")).toEqual([
    [false, 0, ["2 first"]],
    [true, 1, ["1 first"]],
  ]);
});
