import { expect, test } from "vitest";
import type { ModelId, Part } from "../types";
import { demoJobs, fitToPrinter, forgetHours, parseHours, pickAms, placeTool, swapPrinter } from "./setup";
import { printingFrom, slotOn } from "./rack";

const on = (parts: Part[]) =>
  parts
    .filter(p => p.kind === "gear" && p.on)
    .map(p => p.name)
    .sort();

test("a change of model stores the AMS the new printer can't take, and brings it back", () => {
  const parts: Part[] = [];
  swapPrinter(parts, "A1");
  pickAms(parts, "AMS lite");
  swapPrinter(parts, "P2S", "A1");
  pickAms(parts, "AMS 2 Pro");
  expect(on(parts)).toEqual(["AMS 2 Pro", "Bambu Lab P2S"]);
  swapPrinter(parts, "A1", "P2S");
  expect(on(parts)).toContain("AMS lite");
});

test("an AMS added by hand that doesn't fit goes to storage, and a lite takes the boxed ones off", () => {
  const parts: Part[] = [];
  pickAms(parts, "AMS 2 Pro");
  const add = (model: string) => {
    const lite = { ...parts[0], id: "lite", name: "AMS lite", on: true };
    parts.push(lite);
    fitToPrinter(parts, lite, model);
    parts.pop();
    return { lite: lite.on, boxed: parts[0].on };
  };
  expect(add("P2S")).toEqual({ lite: false, boxed: true });
  expect(add("A1")).toEqual({ lite: true, boxed: false });
});

test("an X2D starts with its hotends, and a P2S keeps one of two on and back", () => {
  const parts: Part[] = [];
  swapPrinter(parts, "X2D");
  const hotends = () => parts.filter(p => p.kind === "nozzle");
  expect(hotends().map(p => [p.qty, p.on])).toEqual([[3, true]]);
  parts.push({ ...hotends()[0], id: "other", material: "Tungsten carbide", qty: 1, on_at: 5 });
  const used = new Set<"X2D" | "P2S">(["X2D"]);
  swapPrinter(parts, "P2S", "X2D", used);
  expect(hotends().map(p => p.on)).toEqual([false, true]);
  swapPrinter(parts, "X2D", "P2S", used);
  expect(hotends().map(p => p.on)).toEqual([true, true]);
});

test("the demo's jobs go by the AMS", () => {
  const jobs = ["x", "tubes", "dry", "lite", "litetubes"].map(id => ({ id }));
  const ids = (ams: string) => demoJobs(jobs, "A1", ams).map(job => job.id);
  expect(ids("AMS lite")).toEqual(["x", "lite", "litetubes"]);
  expect(ids("AMS 2 Pro")).toEqual(["x", "tubes", "dry"]);
});

test("an A1 and a mini share a hotend, and each has its own plate", () => {
  const parts: Part[] = [];
  const used = new Set<"A1" | "A1 mini">();
  swapPrinter(parts, "A1", "", used);
  swapPrinter(parts, "A1 mini", "A1", used);
  const fitted = (kind: string) => parts.filter(p => p.kind === kind && p.on).map(p => p.bed ?? "");
  expect([fitted("nozzle"), fitted("plate")]).toEqual([[""], ["180"]]);
  expect(on(parts)).toEqual(["Bambu Lab A1 mini"]);
});

test("an H3C and a P3C start with their tools, and a hotend is never on by itself", () => {
  const parts: Part[] = [];
  const used = new Set<ModelId>();
  const rack = () =>
    parts
      .filter(p => p.kind === "tool" && p.on)
      .map(p => p.position)
      .sort();
  swapPrinter(parts, "P2S", "", used);
  pickAms(parts, "AMS HT");
  pickAms(parts, "AMS 2 Pro");
  swapPrinter(parts, "H3C", "P2S", used);
  expect(rack()).toEqual([1, 2, 3, 4, 5, 6, 7, 8, 9]);
  expect(parts.filter(p => p.kind === "nozzle" && p.on)).toEqual([]);
  expect(on(parts)).toEqual(["AMS HT", "Bambu Lab H3C"]);
  swapPrinter(parts, "P3C", "H3C", used);
  expect(rack()).toEqual([1, 2, 3, 4, 5]);
  swapPrinter(parts, "H3C", "P3C", used);
  expect(rack()).toHaveLength(9);
  swapPrinter(parts, "P2S", "H3C", used);
  expect(rack()).toEqual([]);
  expect(parts.filter(p => p.kind === "nozzle" && p.on)).toHaveLength(1);
  expect(on(parts)).toEqual(["AMS 2 Pro", "AMS HT", "Bambu Lab P2S"]);
});

test("a sixth tool takes nothing off, and a full rack asks for a position", () => {
  const parts: Part[] = [];
  swapPrinter(parts, "P3C");
  const add = (position?: number) => {
    const tool = { ...parts.find(p => p.kind === "tool")!, id: `new-${parts.length}`, on: true, position };
    placeTool(parts, tool, "P3C", !!position);
    parts.push(tool);
    return tool.position;
  };
  expect([add(), add()]).toEqual([6, 7]);
  expect(() => add()).toThrow("All 7 slots are taken");
  expect(add(3)).toBe(3);
  expect(parts.filter(p => p.kind === "tool" && p.on)).toHaveLength(7);
});

test("a loose tool keeps its hours only if the printer can tell it from the others", () => {
  for (const [model, loose] of [
    ["H3C", 38],
    ["P3C", undefined],
  ] as const) {
    const parts: Part[] = [];
    swapPrinter(parts, model);
    const tool = parts.find(p => p.kind === "tool")!;
    const turn = (on: boolean) => {
      tool.on = on;
      forgetHours(parts);
      return tool.hours;
    };
    expect([turn(false), turn(true)]).toEqual([loose, 38]);
  }
});

test("the running print changes tools, with nothing printing in between", () => {
  const seen = Array.from({ length: 80 }, (_, second) => printingFrom("0-2", second));
  expect(new Set(seen)).toEqual(new Set(["0-2", null, "0-3"]));
  expect(printingFrom("0-1", 38)).toBe("0-1");
  expect([slotOn("H3C", "0-1"), slotOn("P3C", "0-1"), slotOn("P2S", "0-1")]).toEqual(["32-1", "33-1", "0-1"]);
});

test("the demo reads typed hours as the server does", () => {
  const typed = { "968 h": 968, "968,5": 968.5, "1 234": 1234, "1,234.5": 1234.5, "1.234,5": 1234.5, "0.0": 0 };
  expect(Object.keys(typed).map(parseHours)).toEqual(Object.values(typed));
  for (const refused of ["1,234", "1.234", "-1", "abc", "100001"]) expect(() => parseHours(refused)).toThrow();
});
