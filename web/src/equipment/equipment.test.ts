import { expect, test } from "vitest";
import type { AmsUnit, CareTask, Part, Printer } from "../types";
import * as care from "./care";
import * as parts from "./parts";
import { arrange, fittedTools, misfits, wallFrom } from "./setup";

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

test("a job can count hours of printing, or wait until the printer asks", () => {
  const filter = (left: number) => task({ id: "filter", unit: "hours", left });
  expect([1439, 1, 0].map(left => care.dueOf(filter(left)))).toEqual(["in 1439 hours", "in 1 hour", "Due now"]);
  expect([25, 24, 0].map(left => care.lateOf(filter(left)))).toEqual(["", "soon", "due"]);
  const belts = task({ id: "belts", unit: "asked", left: null });
  expect([care.dueOf(belts), care.lateOf(belts)]).toEqual(["When asked", ""]);
  const asked = { ...belts, id: "asked", left: 0, says: true };
  expect([care.dueOf(asked), care.lateOf(asked)]).toEqual(["Due now", "due"]);
  const order = care.byUrgency([belts, filter(100), task({ id: "days", left: 20 }), asked]);
  expect(order.map(t => t.id)).toEqual(["asked", "days", "filter", "belts"]);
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

test("the more stands on the desk, the wider the page has to be to hang things above it", () => {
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
  expect(from({ name: "AMS 2 Pro", on: true })).toBe(1064);
  expect(from({ name: "AMS 2 Pro", on: true }, { name: "AMS HT", on: true })).toBe(Infinity);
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

test("an A1 carries no AMS, so the lite stands beside it, with room left above the desk", () => {
  const gear = [
    part({ kind: "gear", name: "Bambu Lab A1", on: true }),
    part({ kind: "gear", name: "AMS lite", on: true }),
  ];
  const desk = arrange(gear, { status: "online", units: [{ ...unit("AMS lite"), model: "AMS lite" }] }, "A1");
  expect([desk.top, desk.rest.map(x => [x.part.name, x.lite, x.unit?.name])]).toEqual([
    null,
    [["AMS lite", true, "AMS lite"]],
  ]);
  expect(wallFrom(desk)).toBe(1040);
});

test("an AMS the printer can't take is told apart", () => {
  expect(misfits("gear", "AMS lite", "P2S")).toBe(true);
  expect(misfits("gear", "AMS lite", "A1")).toBe(false);
  expect(misfits("gear", "Bambu Lab AMS 2 Pro", "A1")).toBe(false);
  expect(misfits("care", "AMS lite", "P2S")).toBe(false);
  expect(misfits("gear", "AMS lite", "")).toBe(false);
});

const tool = (id: string, p: Partial<Part>) => part({ id, kind: "tool", name: "PrintTool", size: "0.4", ...p });

test("the rack lists every position, then the tools that aren't in it", () => {
  const all = [
    tool("spare", {}),
    tool("wish", { state: "wishlist" }),
    tool("b", { on: true, position: 5 }),
    tool("a", { on: true, position: 2 }),
  ];
  const { positions, others } = parts.rackOf(all, "P3C");
  expect(positions.map(p => p.part?.id ?? p.says)).toEqual(["Empty", "a", "Empty", "Empty", "b", "Empty", "Empty"]);
  expect(others.map(p => p.id)).toEqual(["spare", "wish"]);
  expect(parts.rackOf(all, "P2S")).toMatchObject({ positions: [], others: [{}, {}, {}, {}] });
  expect(parts.pegboard(all)).toEqual([]); // they aren't hung a second time
  expect(parts.partName(all[0])).toBe("0.4 mm PrintTool");
  expect([parts.hoursOf(tool("x", { hours: 13.6 })), parts.hoursOf(tool("x", {}))]).toEqual(["14 h printed", ""]);
});

test("a printer's own AMS is part of its drawing, with the external ones beside it", () => {
  const own = { ...unit("AMS"), model: "AMS 3H", built_in: true };
  const pro = { ...unit("AMS 2 Pro"), model: "AMS 2 Pro" };
  const gear = [
    part({ kind: "gear", name: "Bambu Lab H3C", on: true }),
    part({ kind: "gear", name: "AMS 2 Pro", on: true }),
  ];
  const printer: Printer = { status: "online", units: [own, pro] };
  const desk = arrange(gear, printer, "H3C");
  expect([desk.own, desk.top, desk.rest.map(x => x.unit)]).toEqual([own, null, [pro]]);
  expect(fittedTools([tool("a", { on: true, position: 2 })], printer)).toEqual([2]);
});

test("a tool can be put in any slot of the rack, also with every tool taken off", () => {
  const tool = (position: number, on = true) => ({ id: `t${position}`, kind: "tool", on, position }) as Part;
  expect(parts.slotsOf([], "H3C").map(s => s.n)).toEqual([1, 2, 3, 4, 5, 6, 7, 8, 9]);
  const slots = parts.slotsOf([tool(2), tool(3, false)], "P3C");
  expect(slots.map(s => s.part?.id)).toEqual([undefined, "t2", undefined, undefined, undefined, undefined, undefined]);
  expect(parts.slotsOf([], "P2S")).toEqual([]);
});

test("a desk has its own units, and what's in no printer is in storage", () => {
  const unit = (more: Partial<Part>) =>
    ({ id: "a", kind: "gear", name: "AMS 2 Pro", state: "here", on: false, qty: 3, ...more }) as Part;
  const other = [{ name: "Attic", count: 1 }];
  const { top, rest, stored } = arrange([unit({ on: true, used: 1, others: other })], { status: "off" }, "P2S");
  expect([!!top, rest.length, stored.ams.map(x => x.part.on)]).toEqual([true, 0, [false]]);
  const elsewhere = arrange([unit({ qty: 1, used: 0, others: other })], { status: "off" }, "P2S");
  expect([elsewhere.top, elsewhere.rest.length, elsewhere.stored.ams.length]).toEqual([null, 0, 0]);
});

test("an accessory in use on another printer says where", () => {
  const plate = (more: Partial<Part>) => ({ kind: "plate", state: "here", on: false, qty: 1, ...more }) as Part;
  const only = plate({ used: 0, others: [{ name: "Attic", count: 1 }] });
  expect([parts.elsewhere(only), parts.isOut(only)]).toEqual([["On the Attic"], true]);
  const two = plate({ ...only, qty: 2 });
  expect([parts.elsewhere(two), parts.isOut(two)]).toEqual([["One on the Attic"], false]);
  expect(parts.isOut({ ...two, on: true, used: 1 })).toBe(true);
});
