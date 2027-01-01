import { beforeEach, expect, test, vi } from "vitest";
import catalog from "../../demo/public/catalog.json";
import type { ProjectList, ServerState, SetupView, UpdatesView, Usage } from "../types";
import { RELEASES, VERSION } from "./data";

const A1_MINI = { printer: "new", model: "A1 mini", ams: "AMS lite", ip: "192.168.1.21", serial: "0300AA0", code: "1" };

let ask: <T>(path: string, body?: object) => Promise<T>;

beforeEach(async () => {
  vi.resetModules(); // the demo remembers changes
  vi.stubGlobal("location", { href: "http://demo.test/" });
  const { demoFetch } = await import("./server");
  const answer = demoFetch(async () => Response.json(catalog));
  ask = async (path, body) => {
    const reply = await answer(path, body && { method: "POST", body: JSON.stringify(body) });
    const value = await reply.json();
    if (!reply.ok) throw new Error(value.error);
    return value;
  };
});

const state = () => ask<ServerState>("/api/state");
const names = async () => (await state()).printers.map(p => p.name);
/** The names of what's in use at a printer. */
const usedAt = ({ parts }: ServerState, id: string) =>
  parts.filter(p => p.in_use?.[id] && ["gear", "plate"].includes(p.kind)).map(p => p.name);

test("the demo starts with one printer", async () => {
  const { printers, spools } = await state();
  expect(printers.map(p => [p.id, p.name, p.printer.job?.name])).toEqual([["first", "P2S", "ripple_vase"]]);
  expect(spools.find(s => s.in_print)?.loaded).toBe("AMS slot 3");
});

test("one that's added has spools and a print of its own, and the first stays as it was", async () => {
  const before = await state();
  const { printer, connected } = await ask<{ printer: string; connected: boolean }>("/api/setup/printer", A1_MINI);
  const after = await state();
  const [first, added] = after.printers;
  expect([connected, added.id, added.name, added.printer.job?.name]).toEqual([true, printer, "A1 mini", "bishop"]);
  expect(first.printer.units).toEqual(before.printers[0].printer.units);
  const loaded = after.printers.flatMap(p => p.printer.units!.flatMap(u => u.slots.map(s => s.spool))).filter(Boolean);
  expect(new Set(loaded).size).toBe(loaded.length);
  expect(added.printer.units!.flatMap(u => u.slots.filter(s => s.loaded))).toHaveLength(4);
  expect(after.spools.filter(s => s.in_print).map(s => [s.loaded_in, s.loaded.split(", ")[0]])).toEqual(
    expect.arrayContaining([
      ["first", "P2S"],
      [printer, "A1 mini"],
    ]),
  );
  expect(usedAt(after, "first")).toEqual(usedAt(before, "first"));
  expect(usedAt(after, printer).sort()).toEqual(["AMS lite", "Bambu Lab A1 mini", "Textured PEI plate"]);
  const running = (await ask<ProjectList>("/api/projects")).projects
    .flatMap(p => p.pieces.flatMap(piece => piece.files.flatMap(f => f.prints)))
    .filter(run => !run.ended);
  expect(running.map(run => run.printer).sort()).toEqual([printer, "first"].sort());
});

test("two of a kind get different names and things of their own", async () => {
  await ask("/api/setup/printer", { printer: "new", model: "P2S", ams: "AMS" });
  await ask("/api/setup/printer", { printer: "new", model: "A1", ams: "AMS lite" });
  await ask("/api/setup/printer", { printer: "new", model: "A1", ams: "AMS lite" });
  expect(await names()).toEqual(["P2S", "P2S 2", "A1", "A1 2"]);
  const { parts, printers } = await state();
  expect(new Set(parts.map(p => p.id)).size).toBe(parts.length);
  for (const { id } of printers) expect(usedAt({ parts } as ServerState, id)).toHaveLength(id === "first" ? 4 : 3);
});

test("trying again changes the one that was added, and one that's there already is refused", async () => {
  const wrong = await ask<{ printer: string; problem: string }>("/api/setup/printer", { ...A1_MINI, code: "00000000" });
  expect(wrong.problem).toMatch("access code");
  await ask("/api/setup/printer", { ...A1_MINI, printer: wrong.printer });
  expect(await names()).toEqual(["P2S", "A1 mini"]);
  await expect(ask("/api/setup/printer", A1_MINI)).rejects.toThrow("That's your A1 mini, which is already set up");
  await expect(ask("/api/care", { task: "xy" })).rejects.toThrow("Pick a printer");
});

test("a fresh install has no printer, and a job done on one isn't done on the other", async () => {
  await ask("/api/demo/fresh", {});
  expect([(await names()).length, (await ask<SetupView>("/api/setup")).printers]).toEqual([0, []]);
  await ask("/api/setup/printer", { ...A1_MINI, model: "P2S", serial: "22E1", ams: "AMS" });
  const { printer } = await ask<{ printer: string }>("/api/setup/printer", {
    printer: "new",
    model: "P2S",
    ams: "AMS",
  });
  await ask("/api/care", { printer, task: "xy" });
  const done = (await state()).printers.map(p => !!p.care!.tasks.find(t => t.id === "xy")!.last);
  expect(done).toEqual([false, true]);
});

test("the scene with two printers, and back", async () => {
  await ask("/api/demo/scene", { scene: "printers" });
  expect(await names()).toEqual(["P2S", "A1 mini"]);
  await ask("/api/demo/scene", { scene: "standard" });
  const back = await state();
  expect([back.printers.length, usedAt(back, "first").length]).toEqual([1, 4]);
});

test("the scene with a later plate printing says which, and back", async () => {
  const job = async () => (await state()).printers[0].printer.job;
  await ask("/api/demo/scene", { scene: "plate" });
  expect(await job()).toMatchObject({ name: "both_cutters_plate_2", plate: 2 });
  await ask("/api/demo/scene", { scene: "standard" });
  expect(await job()).toMatchObject({ name: "ripple_vase", plate: 0 });
});

test("a printer that's removed leaves everything, and comes back as it was", async () => {
  const { printer } = await ask<{ printer: string }>("/api/setup/printer", A1_MINI);
  await ask("/api/setup/printer/name", { printer, name: " Shed " });
  await expect(ask("/api/setup/printer/name", { printer, name: "p2s" })).rejects.toThrow("already have");
  const job = (await state()).printers[1].care!.tasks[0].id;
  await ask("/api/care", { printer, task: job });
  const before = await state();
  await ask("/api/setup/printer/remove", { printer });
  const without = await state();
  expect(without.printers.map(p => p.name)).toEqual(["P2S"]);
  expect([without.parts.length, without.spools.length]).toEqual([before.parts.length, before.spools.length]);
  expect([usedAt(without, printer), usedAt(without, "first")]).toEqual([[], usedAt(before, "first")]);
  const back = await ask<{ printer: string }>("/api/setup/printer", {
    printer: "new",
    model: "A1 mini",
    ams: "AMS lite",
  });
  const after = await state();
  expect([back.printer, await names()]).toEqual([printer, ["P2S", "Shed"]]);
  expect(usedAt(after, printer)).toEqual(usedAt(before, printer));
  expect(after.parts).toHaveLength(before.parts.length);
  expect(after.printers[1].care!.tasks.find(t => t.id === job)!.last).toBeGreaterThan(0);
});

test("the demo's own printer can go, and a scene brings it back", async () => {
  await ask("/api/setup/printer/remove", { printer: "first" });
  expect(await names()).toEqual([]);
  await ask("/api/demo/scene", { scene: "standard" });
  const back = await state();
  expect([back.printers[0].name, usedAt(back, "first").length]).toEqual(["P2S", 4]);
});

test("a look is saved for every spool of the filament, and reset gives back the maker's colors", async () => {
  const dawn = async () => (await state()).spools.find(s => s.color === "Dawn Radiance")!;
  const { id, hex } = await dawn();
  await ask("/api/spool", { id, look: { hex: ["#000000"] } });
  expect([(await dawn()).look, (await dawn()).hex]).toEqual([{ hex: ["#000000"] }, hex]);
  expect(Object.keys((await state()).looks!)).toEqual(["bambu lab|pla silk|dawn radiance"]);
  await ask("/api/spool", { id, reset: true, hex, clear: false });
  expect([(await dawn()).look, (await state()).looks]).toEqual([undefined, {}]);
});

/** Every spool is in one slot at most, and nothing's in use more often than there is of it. */
async function expectNothingTwice() {
  const now = await state();
  const loaded = now.printers.flatMap(p => p.printer.units?.flatMap(u => u.slots.map(s => s.spool)) ?? []);
  const ids = loaded.filter(Boolean);
  expect(new Set(ids).size).toBe(ids.length);
  expect(new Set(now.parts.map(p => p.id)).size).toBe(now.parts.length);
  for (const part of now.parts)
    expect(
      Object.values(part.in_use ?? {}).reduce((a, b) => a + b, 0),
      part.name,
    ).toBeLessThanOrEqual(part.qty);
  return now;
}

test("an H3C beside a P2S has its own slots and tools, and the P2S keeps its own", async () => {
  const before = await state();
  const connection = { ip: "192.168.1.30", serial: "", code: "" };
  const { printer } = await ask<{ printer: string }>("/api/setup/printer", {
    printer: "new",
    model: "H3C",
    ...connection,
  });
  const { parts, printers } = await expectNothingTwice();
  expect(printers.map(p => p.name)).toEqual(["P2S", "H3C"]);
  expect(printers[0].printer.units).toEqual(before.printers[0].printer.units);
  expect(usedAt({ parts } as ServerState, "first")).toEqual(usedAt(before, "first"));
  const tools = parts.filter(p => p.kind === "tool");
  expect(tools.length).toBeGreaterThan(0);
  expect(tools.every(t => !t.in_use?.first)).toBe(true);
  expect(tools.some(t => t.in_use?.[printer])).toBe(true);
});

test("four printers, then one gone from the middle and back", async () => {
  await ask("/api/setup/printer", A1_MINI);
  await ask("/api/setup/printer", {
    printer: "new",
    model: "P2S",
    ams: "AMS",
    ip: "192.168.1.31",
    serial: "22E9",
    code: "1",
  });
  await ask("/api/setup/printer", {
    printer: "new",
    model: "X2D",
    ams: "AMS 2 Pro",
    ip: "192.168.1.32",
    serial: "20P9",
    code: "1",
  });
  const four = await expectNothingTwice();
  expect(four.printers.map(p => p.name)).toEqual(["P2S", "A1 mini", "P2S 2", "X2D"]);
  await ask("/api/setup/printer/remove", { printer: four.printers[2].id });
  expect((await expectNothingTwice()).printers.map(p => p.name)).toEqual(["P2S", "A1 mini", "X2D"]);
  await ask("/api/setup/printer", { printer: "new", model: "P2S", ams: "AMS" });
  const back = await expectNothingTwice();
  expect(back.printers.map(p => p.name)).toEqual(["P2S", "A1 mini", "X2D", "P2S 2"]);
  expect(usedAt(back, four.printers[2].id).sort()).toEqual(usedAt(four, four.printers[2].id).sort());
});

test("files can be put together and taken apart", async () => {
  const pieces = async (id: string) =>
    (await ask<ProjectList>("/api/projects")).projects
      .find(p => p.id === id)!
      .pieces.map(p => `${p.name}: ${p.files.map(f => f.label).join(", ")}`)
      .sort();
  const [rook, pawn] = ["Games/chess set/rook.3mf", "Games/chess set/pawn.3mf"];
  await ask("/api/project/piece", { path: pawn, join: rook });
  expect(await pieces("Games/chess set")).toEqual(["bishop: bishop", "rook: rook, pawn"]);
  await ask("/api/project/piece", { path: pawn, alone: true });
  await ask("/api/project/piece", { path: rook, name: "tower" });
  expect(await pieces("Games/chess set")).toEqual(["bishop: bishop", "pawn: pawn", "tower: rook"]);
  expect(await pieces("headphone stand")).toEqual(["headphone stand: wide, headphone stand"]);
});

test("only the owner marks the one to print, and differences name the file they're with", async () => {
  const files = async (id: string) =>
    (await ask<ProjectList>("/api/projects")).projects.find(p => p.id === id)!.pieces[0].files;
  const mark = async (id: string) => (await files(id)).map(f => (f.current ? "*" : "") + f.label);
  expect(await mark("toy rocket")).toEqual(["silk", "rocket"]);
  expect((await files("toy rocket")).map(f => f.changes?.than)).toEqual(["rocket", undefined]);
  await ask("/api/project/file", { path: "toy rocket/rocket.3mf", current: true });
  expect(await mark("toy rocket")).toEqual(["*rocket", "silk"]);
  await ask("/api/project/file", { path: "toy rocket/rocket.3mf", current: false });
  expect(await mark("toy rocket")).toEqual(["silk", "rocket"]);
  await ask("/api/project/piece", { path: "toy rocket/rocket.3mf", alone: true });
  expect((await files("toy rocket"))[0].changes).toBeNull();
});

test("the demo says which release it was built from, and its made-up updates come after that", async () => {
  expect((await state()).update).toMatchObject({ version: DEMO_VERSION, release: true });
  const numbers = [...RELEASES.map(r => r.version), VERSION];
  expect(numbers.toSorted((a, b) => b.localeCompare(a, "en", { numeric: true }))).toEqual(numbers);
  expect(new Set(numbers).size).toBe(3);
});

test("checking finds the made-up update, and looking at it puts the notice away", async () => {
  expect((await state()).update).toMatchObject({ newest: "", notice: false });
  const { releases, install } = await ask<UpdatesView>("/api/updates/check", {});
  expect([releases.length, install]).toEqual([2, "yes"]);
  expect((await state()).update).toMatchObject({ newest: releases[0].version, notice: true });
  await ask("/api/updates/seen", { version: releases[0].version });
  expect((await state()).update).toMatchObject({ newest: releases[0].version, notice: false });
  await ask("/api/demo/scene", { scene: "standard" });
  expect((await state()).update).toMatchObject({ newest: "" });
});

test("an update that fails plays from start to finish", async () => {
  await ask("/api/demo/scene", { scene: "updateFails" });
  const start = Math.floor(Date.now() / 1000) * 1000;
  vi.useFakeTimers({ now: start, toFake: ["Date"] });
  try {
    await ask("/api/updates/install", { version: RELEASES[0].version });
    const seen = [];
    for (const seconds of [0, 2, 4, 8]) {
      vi.setSystemTime(start + seconds * 1000 + 100);
      seen.push((await state()).update?.progress?.step);
    }
    expect(seen).toEqual(["checking", "downloading", "preparing", "switching"]);
    vi.setSystemTime(start + 10_000);
    await expect(state()).rejects.toThrow("Restarting");
    vi.setSystemTime(start + 14_000);
    expect((await state()).update).toMatchObject({
      version: VERSION,
      progress: { step: "put-back", reason: "no-start" },
    });
    expect((await ask<UpdatesView>("/api/updates")).install).toBe("yes");
  } finally {
    vi.useRealTimers();
    await ask("/api/demo/scene", { scene: "standard" });
  }
});

test("the hours typed from a printer's screen are its own, and come back with it", async () => {
  const { printer } = await ask<{ printer: string }>("/api/setup/printer", A1_MINI);
  const type = (hours: string, more = {}) => ask("/api/setup/printer/hours", { printer: "first", hours, ...more });
  const hours = async () => (await state()).printers.map(p => p.care!.hours);
  expect(await type("968")).toEqual({ saved: true });
  expect(await hours()).toEqual([968, 0]);
  expect(await type("10")).toEqual({ saved: false, known: 144 });
  expect(await hours()).toEqual([968, 0]);
  expect(await type("10", { sure: true })).toEqual({ saved: true });
  await type("");
  expect(await hours()).toEqual([144, 0]);
  await ask("/api/setup/printer/hours", { printer, hours: "12" });
  await ask("/api/setup/printer/remove", { printer });
  await ask("/api/setup/printer", A1_MINI);
  expect(await hours()).toEqual([144, 12]);
});

test("an air filter that was never logged counts all hours on the printer", async () => {
  await ask("/api/setup/printer", { printer: "first", model: "H3C" });
  const filter = async () => (await state()).printers[0].care!.tasks.find(t => t.id === "filter")!;
  const others = async () => (await state()).printers[0].care!.tasks.filter(t => t.id !== "filter").map(t => t.left);
  const before = await others();
  await ask("/api/setup/printer/hours", { printer: "first", hours: "1300" });
  expect(await filter()).toMatchObject({ left: 140, count: 1300, all: true });
  expect(await others()).toEqual(before);
  await ask("/api/care", { printer: "first", task: "filter" });
  expect(await filter()).toMatchObject({ left: 1440, count: 0 });
  expect((await filter()).all).toBeUndefined();
});

test("signing in on a fresh start finds past prints after a moment", async () => {
  await ask("/api/demo/fresh", {});
  await ask("/api/setup/printer", { printer: "new", model: "P2S", ams: "AMS 2 Pro" });
  const start = Date.now();
  vi.useFakeTimers({ now: start, toFake: ["Date"] });
  try {
    const seen = async () => {
      const { cloud, printers } = await state();
      return [cloud.reading, printers[0].care!.known];
    };
    expect(await seen()).toEqual([false, 0]);
    await ask("/api/setup/bambu/login", {});
    expect(await seen()).toEqual([true, 0]);
    vi.setSystemTime(start + 10_000);
    expect(await seen()).toEqual([false, 144]);
  } finally {
    vi.useRealTimers();
  }
});

test("projects can be made in groups, moved and renamed, with what was printed from them", async () => {
  const list = () => ask<ProjectList>("/api/projects");
  const ids = async () => (await list()).projects.map(p => p.id);
  const signs = (await ids()).filter(id => id.endsWith("/door sign"));
  expect(signs).toEqual(["Gifts/For Leo/door sign", "Gifts/For Mia/door sign"]);
  const made = await ask("/api/project/new", { name: "lamp", group: "Gifts", new_group: "For Sam" });
  expect(made).toEqual({ id: "Gifts/For Sam/lamp" });
  await expect(ask("/api/project/new", { name: "lighthouse", group: "Gifts" })).rejects.toThrow("already");
  const vase = await ask("/api/project/edit", { project: "ripple vase", group: "Gifts" });
  expect(vase).toEqual({ id: "Gifts/ripple vase" });
  await ask("/api/project/edit", { project: "Gifts/ripple vase", name: "vase" });
  const moved = (await list()).projects.find(p => p.id === "Gifts/vase")!;
  expect([moved.printing, moved.photo?.path]).toEqual([true, "Gifts/vase/photo_1.jpg"]);
  expect(moved.pieces.map(p => p.front).sort()).toEqual(["Gifts/vase/ripple_vase.3mf", "Gifts/vase/saucer.3mf"]);
  const { lines } = await ask<Usage>("/api/usage");
  expect(lines.filter(l => l.project === "ripple vase")).toEqual([]);
  expect(lines.some(l => l.file === "Gifts/vase/ripple_vase.3mf")).toBe(true);
});

test("a loose file goes into a project, and a print to its file", async () => {
  await ask("/api/project/move", { path: "spool_adapter.3mf", project: "phone dock" });
  await ask("/api/project/print", { id: "unmatched", path: "Games/chess set/rook.3mf" });
  const { projects, loose, prints } = await ask<ProjectList>("/api/projects");
  expect([loose, prints]).toEqual([[], []]);
  expect(projects.find(p => p.id === "phone dock")!.pieces.map(p => p.name)).toContain("spool adapter");
  const rook = projects.flatMap(p => p.pieces).find(p => p.name === "rook")!.files[0];
  expect(rook.prints.map(p => p.id)).toContain("unmatched");
});
