import { expect, test } from "vitest";
import type { Part } from "../types";
import { demoJobs, fitToPrinter, pickAms, swapPrinter } from "./setup";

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
