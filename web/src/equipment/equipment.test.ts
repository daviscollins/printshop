import { expect, test } from "vitest";
import type { AmsUnit, CareTask, Part, Printer } from "../types";
import * as care from "./care";
import * as parts from "./parts";
import { arrange, misfits, wallFrom } from "./setup";

const part = (p: Partial<Part>): Part => ({
  id: p.name ?? "x",
  kind: "plate",
  name: "",
  detail: "",
  size: "",
  material: "",
  surface: "",
  finish: "",
  qty: 1,
  low: null,
  state: "here",
  on: false,
  place: "",
  link: "",
  price: null,
  note: "",
  ...p,
});
const unit = (name: string): AmsUnit => ({ id: name, name, humidity: 20.4, temp: 25, drying: 0, slots: [] });
const task = (t: Partial<CareTask>): CareTask => ({
  id: "t",
  name: "",
  must: false,
  how: "",
  every: "",
  last: 0,
  from: 0,
  left: 10,
  unit: "days",
  have: [],
  ...t,
});

test("a nozzle's name starts with its size", () => {
  expect(parts.partName(part({ kind: "nozzle", size: "0.4", name: "Hotend" }))).toBe("0.4 mm hotend");
  expect(parts.partName(part({ name: "Smooth PEI plate" }))).toBe("Smooth PEI plate");
});

test("material leaves out what the name already says", () => {
  expect(parts.madeOf(part({ kind: "nozzle", name: "Hotend" }))).toBe("Material not set");
  expect(parts.madeOf(part({ name: "PEI plate", surface: "textured", finish: "Coarse gold" }))).toBe(
    "Textured, Coarse gold",
  );
  expect(parts.madeOf(part({ name: "Textured PEI plate", surface: "textured" }))).toBe("");
  expect(parts.madeOf(part({ name: "PEI plate", surface: "textured", finish: "Dual-texture" }))).toBe("Dual-texture");
});

test("the state of a part", () => {
  expect(parts.partState(part({ state: "ordered" }))).toBe("On the way");
  expect(parts.partState(part({ qty: 0 }))).toBe("None left");
  expect(parts.partState(part({ on: true }))).toBe("On the printer");
  expect(parts.partState(part({ on: true, qty: 2 }))).toBe("");
  expect(parts.partState(part({ qty: 2, low: 2 }))).toBe("Running low");
  const hotend = part({ kind: "nozzle", on: true, qty: 2 });
  expect(parts.fittedCount(hotend, [hotend], "X2D")).toBe(2);
  expect(parts.fittedCount(hotend, [hotend], "P2S")).toBe(1);
  expect(parts.fittedCount(hotend, [hotend, part({ id: "other", kind: "nozzle", on: true })], "X2D")).toBe(1);
  expect(parts.partState(hotend, 2)).toBe("Two on the printer");
  expect(parts.isOut(hotend, 2)).toBe(true);
  expect(parts.partState(part({ kind: "gear" }))).toBe("In storage");
});

test("the pegboard is grouped, with orders last and sizes in order", () => {
  const board = parts.pegboard([
    part({ id: "a", kind: "nozzle", name: "Hotend", size: "0.6" }),
    part({ id: "b", kind: "nozzle", name: "Hotend", size: "0.4" }),
    part({ id: "c", kind: "nozzle", name: "Hotend", size: "0.2", state: "ordered" }),
    part({ id: "d", name: "Plate" }),
    part({ id: "e", kind: "gear", name: "AMS" }),
  ]);
  expect(board.map(s => [s.kind, s.parts.map(p => p.id).join("")])).toEqual([
    ["plate", "d"],
    ["nozzle", "bac"],
  ]);
});

test("wishes come last, and a wished-for AMS is on the pegboard and not the desk", () => {
  const wish = part({ id: "w", name: "Plate", state: "wishlist" });
  const ams = part({ id: "g", kind: "gear", name: "AMS HT", state: "wishlist" });
  const board = parts.pegboard([wish, ams, part({ id: "o", name: "Plate", state: "ordered" }), part({ id: "h" })]);
  expect(board.map(s => s.parts.map(p => p.id).join(""))).toEqual(["how", "g"]);
  expect(parts.partState(wish)).toBe("On the wishlist");
  expect(parts.isOut(wish)).toBe(true);
  expect(arrange([ams], { status: "off" }).empty).toBe(true);
});

test("the AMS in use goes on the printer and the rest beside it", () => {
  const printer: Printer = { status: "online", units: [unit("AMS"), unit("AMS HT")] };
  const setup = arrange(
    [
      part({ kind: "gear", name: "P2S", on: true }),
      part({ kind: "gear", name: "AMS 2 Pro", on: true }),
      part({ kind: "gear", name: "AMS HT", on: true, qty: 2 }),
    ],
    printer,
  );
  expect(setup.main?.name).toBe("P2S");
  expect([setup.top?.part.name, setup.top?.unit?.name]).toEqual(["AMS 2 Pro", "AMS"]);
  expect(setup.rest.map(x => [x.part.name, x.unit?.name])).toEqual([
    ["AMS HT", "AMS HT"],
    ["AMS HT", undefined],
  ]);
  expect(arrange([], { status: "off" }).empty).toBe(true);
});

test("two nozzles read as main and auxiliary, and one as the nozzle", () => {
  const two: Printer = { status: "online", live: { main: 220, auxiliary: 180 } };
  expect(care.readings(two)).toEqual([
    ["Main nozzle", "220°"],
    ["Aux nozzle", "180°"],
  ]);
  expect(care.readings({ status: "online", live: { nozzle: 220 } })).toEqual([["Nozzle", "220°"]]);
});

test("what's fitted names each of two nozzles", () => {
  expect(
    parts.onNow([
      { which: "main", size: "0.4", made: "hardened steel" },
      { which: "auxiliary", size: "0.2", made: "" },
    ]),
  ).toBe("0.4 mm hardened steel nozzle (main) and 0.2 mm nozzle (auxiliary)");
});

test("each AMS shows the readings of its own model", () => {
  const units = [
    { ...unit("AMS"), model: "AMS 2 Pro" },
    { ...unit("AMS 2"), model: "AMS" },
  ];
  const setup = arrange(
    ["AMS", "AMS 2 Pro", "AMS lite"].map(name => part({ kind: "gear", name, on: true })),
    { status: "online", units },
  );
  const matched = [setup.top!, ...setup.rest].map(x => [x.part.name, x.unit?.name]);
  expect(matched).toEqual([
    ["AMS", "AMS 2"],
    ["AMS 2 Pro", "AMS"],
    ["AMS lite", undefined],
  ]);
});

test("only a second big AMS, a third AMS HT or another printer takes the wall above the desk", () => {
  const from = (...more: Partial<Part>[]) =>
    wallFrom(
      arrange(
        [{ name: "P2S", on: true }, { name: "AMS 2 Pro", on: true }, ...more].map((p, i) =>
          part({ id: `g${i}`, kind: "gear", ...p }),
        ),
        { status: "off" },
      ),
    );
  expect(from()).toBe(840);
  expect(from({ name: "AMS HT", on: true })).toBe(840);
  expect(from({ name: "AMS HT", qty: 2, on: true })).toBe(946);
  expect(from({ name: "AMS HT", qty: 3, on: true })).toBe(Infinity);
  expect(from({ name: "AMS 2 Pro", on: true })).toBe(Infinity);
  expect(from({ name: "AMS 2 Pro" }, { name: "Bambu Lab P1S" })).toBe(840); // in storage, so not on the desk
});

test("maintenance is sorted by urgency", () => {
  const sorted = care.byUrgency([
    task({ id: "later", left: 9 }),
    task({ id: "prints", left: 4, unit: "prints" }),
    task({ id: "due", left: -3 }),
  ]);
  expect(sorted.map(t => t.id)).toEqual(["due", "prints", "later"]);
  expect(care.dueOf(task({ left: 1 }))).toBe("in 1 day");
  expect(care.dueOf(task({ left: 28 }))).toBe("in 4 weeks");
  expect([
    care.lateOf(task({ left: 0 })),
    care.lateOf(task({ left: 7 })),
    care.lateOf(task({ left: 7, unit: "prints" })),
  ]).toEqual(["due", "soon", ""]);
});

test("the hour meter", () => {
  const d = care.odometer(23.4);
  expect(d.map(x => x.digit).join("")).toBe("00234");
  expect(d.map(x => x.zero)).toEqual([true, true, false, false, false]);
  expect(d.at(-1)?.tenth).toBe(true);
});

test("only what's in use stands on the desk, and the rest is in storage", () => {
  const gear = [
    part({ kind: "gear", name: "Bambu Lab P2S", on: false }),
    part({ kind: "gear", name: "Bambu Lab P1S", on: true }),
    part({ kind: "gear", name: "AMS 2 Pro", on: true }),
    part({ kind: "gear", name: "AMS", on: false }),
    part({ kind: "gear", name: "AMS HT", state: "ordered" }),
  ];
  const desk = arrange(gear, { status: "off" });
  expect([desk.main?.name, desk.top?.part.name, desk.rest.length]).toEqual(["Bambu Lab P1S", "AMS 2 Pro", 0]);
  expect(desk.stored.printers.map(p => p.name)).toEqual(["Bambu Lab P2S"]);
  expect(desk.stored.ams.map(x => x.part.name)).toEqual(["AMS", "AMS HT"]);
});

test("an A1 carries no AMS, so the lite stands beside it and counts as wide", () => {
  const gear = [
    part({ kind: "gear", name: "Bambu Lab A1", on: true }),
    part({ kind: "gear", name: "AMS lite", on: true }),
  ];
  const desk = arrange(gear, { status: "online", units: [{ ...unit("AMS lite"), model: "AMS lite" }] }, "A1");
  expect([desk.top, desk.rest.map(x => [x.part.name, x.lite, x.unit?.name])]).toEqual([
    null,
    [["AMS lite", true, "AMS lite"]],
  ]);
  expect(wallFrom(desk)).toBe(Infinity);
});

test("an AMS the printer can't take is told apart", () => {
  expect(misfits("gear", "AMS lite", "P2S")).toBe(true);
  expect(misfits("gear", "AMS lite", "A1")).toBe(false);
  expect(misfits("gear", "Bambu Lab AMS 2 Pro", "A1")).toBe(false);
  expect(misfits("care", "AMS lite", "P2S")).toBe(false);
  expect(misfits("gear", "AMS lite", "")).toBe(false);
});
