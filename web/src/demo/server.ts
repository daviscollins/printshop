// Stands in for app/printshop when there's no server: it answers /api/ from data.ts and remembers changes until
// the page is reloaded.
import { isHex } from "../lib/color";
import type {
  CatalogColor,
  ModelId,
  Part,
  PrintRun,
  Project,
  ProjectFile,
  ProjectList,
  Settings,
  SetupView,
  Spool,
  State,
  Usage,
  Version,
  AmsUnit,
} from "../types";
import { amsOf, modelOf } from "../lib/models";
import assets from "./assets.json";
import * as data from "./data";
import { isScene, playScene } from "./scenarios";
import { demoTools, fillTower, isTower, ownAms, printingFrom, slotOn } from "./rack";
import {
  boxSpares,
  connectPrinter,
  demoJobs,
  HINT,
  fitHotends,
  fitToPrinter,
  forgetHours,
  pickAms,
  placeTool,
  swapPrinter,
} from "./setup";

type Body = Record<string, any>;

const OFF = "That's switched off in the demo";
const ASSETS: Record<string, { sha: string; size: number }> = assets;

let catalog: CatalogColor[];
let spools: Spool[];
let parts: Part[];
const tasks = {
  P2S: data.makeTasks("P2S"),
  P1S: data.makeTasks("P1S"),
  A1: data.makeTasks("A1"),
  "A1 mini": data.makeTasks("A1 mini"),
  X2D: data.makeTasks("X2D"),
  H3C: data.makeTasks("H3C"),
  P3C: data.makeTasks("P3C"),
};
let projects: Project[];
let loose: ProjectFile[];
let low = 150;
let settings: Settings = { cost: true, kg_price: 22.99, edge_g: 30, hide_usage: false };
let rev = 1;
let model: ModelId | "" = "P2S";
let ams = "AMS 2 Pro";
let connection: SetupView["connection"] = { ip: "192.168.1.20", serial: "22E8AJ000000000", has_code: true };
let signedIn = true;
/** The models that have had their stock parts. */
let used = new Set<ModelId>(["P2S"]);
/** Showing printshop as it is right after installing. */
let fresh = false;
const slots = { ...data.SLOTS };
/** The slot that's printed from, or null without a print. */
let feeding: string | null = "0-1";
/** What was in the slots before a printer with an AMS of its own was picked. */
let usual: Record<string, string> | null = null;
/** What was taken off with "Used some". */
const byHand: { id: string; grams: number; at: number }[] = [];
/** The spool the scenes are about, as it was. */
let scenic: Spool;
const opened = data.now();

// ── Setting up ──

function fileAt(path: string, kind: ProjectFile["kind"], age: number): ProjectFile {
  const name = path.slice(path.lastIndexOf("/") + 1);
  const { sha, size } = ASSETS[path] ?? { sha: "", size: 0 };
  return {
    name,
    path,
    size,
    mtime: data.daysAgo(age),
    kind,
    ext: name.slice(name.lastIndexOf(".") + 1),
    cloud: false,
    sha,
    thumb: kind === "model",
    plates: kind === "model" ? 1 : 0,
    meta: {},
    settings: {},
    filaments: [],
    saves: [],
    note: "",
    result: "",
    by: "",
    favorite: false,
    drawer: false,
    prints: [],
  };
}

/** Some grams of each of its filaments that's on the shelf. */
function usedBy({ file, filaments }: data.DemoVersion): PrintRun["used"] {
  const grams = Math.round((30 + ((file.length * 37) % 70)) / filaments.length);
  const from = filaments.flatMap(([line, hex]) => spools.find(s => s.line === line && s.hex[0] === hex) ?? []);
  return from.length === filaments.length ? Object.fromEntries(from.map(s => [s.id, grams])) : null;
}

function makeProject({ id, status, notes = "", favorite = false, age, parts }: data.DemoProject): Project {
  const made = parts.map(([name, versions]) => ({
    name,
    versions: versions.map<Version>((v, i) => ({
      ...fileAt(`${id}/${v.file}`, "model", age + (versions.length - 1 - i)),
      plates: v.plates ?? 1,
      note: v.note ?? "",
      result: v.result ?? "",
      by: v.by ?? "",
      settings: { layer_height: v.layer ?? "0.2", printer_model: "Bambu Lab P2S" },
      filaments: v.filaments.map(([line, hex]) => ({ line, hex, have: null })),
      prints: (v.printed ?? []).map(ago => ({
        ...data.run(v.file, ago, 2.5, v.result === "failed" ? "stopped" : "finished"),
        used: usedBy(v),
      })),
      label: v.label ?? "",
      current: v.current ?? versions.length === 1,
      changes: v.changes ?? [],
    })),
  }));
  const files = Object.keys(ASSETS)
    .filter(path => path.startsWith(id + "/") && path.endsWith(".jpg"))
    .map(path => {
      const file = fileAt(path, "picture", age);
      return { ...file, shot: { path, key: file.sha!, small: true } };
    });
  return {
    id,
    status,
    notes,
    link: "",
    bad: "",
    secret: false,
    favorite,
    parts: made,
    files,
    removed: [],
    cover: null,
    photo: files[0]?.shot ?? null,
    picture: null,
    mtime: data.daysAgo(age),
    count: made.reduce((n, p) => n + p.versions.length, 0),
    printing: false,
    won: id === data.PRINTING.path.split("/")[0],
    printed: 0,
  };
}

async function setUp(load: typeof fetch) {
  catalog = await (await load("/catalog.json")).json();
  spools = data.makeSpools(catalog);
  scenic = { ...spools.find(s => s.id === data.SLOTS["0-1"])! };
  parts = data.makeParts();
  projects = data.PROJECTS.map(makeProject);
  loose = [
    {
      ...fileAt("spool_adapter.3mf", "model", 3),
      filaments: [{ line: "PLA Basic", hex: "#000000", have: null }],
    },
  ];
}

// ── As newly installed ──

function startFresh() {
  fresh = true;
  model = "";
  connection = null;
  signedIn = false;
  ams = "";
  usual = null;
  used = new Set();
  spools = [];
  parts = [];
  projects = [];
  loose = [];
  for (const slot of Object.keys(slots)) delete slots[slot];
  // Nothing has been done or printed, so every job is its whole interval away
  for (const list of Object.values(tasks))
    for (const task of list) {
      if (task.left == null) continue;
      const number = Number.parseInt(task.every) || 1;
      const each = task.unit !== "days" ? 1 : task.every.includes("month") ? 30 : task.every.includes("week") ? 7 : 1;
      Object.assign(task, { last: 0, from: data.now(), left: number * each, count: 0 });
    }
}

/** A few spools in the AMS, as a first connection would report them. */
function loadFirstSpools() {
  const loaded = Object.entries(data.SLOTS).filter(([slot]) => slot.startsWith("0-"));
  spools = data.makeSpools(catalog).filter(s => loaded.some(([, id]) => id === s.id));
  if (isTower(model)) {
    const more = data.makeSpools(catalog).filter(s => s.state === "open" && !spools.some(x => x.id === s.id));
    spools.push(...more.slice(0, 3));
  }
  for (const [slot, id] of loaded) slots[slot] = id;
  usual = null;
  if (isTower(model)) toTower();
}

const setSlots = (to: Record<string, string>) => {
  for (const slot of Object.keys(slots)) delete slots[slot];
  Object.assign(slots, to);
};

/** Moves the spools to the printer's own AMS, with a few more from the shelf. */
function toTower() {
  usual ??= { ...slots };
  const more = spools.filter(s => s.state === "open" && !Object.values(usual!).includes(s.id)).map(s => s.id);
  setSlots(fillTower(model, usual, more));
}

// ── What the page asks for ──

const allFiles = () => [...projects.flatMap(p => [...p.parts.flatMap(part => part.versions), ...p.files]), ...loose];
const loadedIn = (id: string) => Object.keys(slots).find(slot => slots[slot] === id);
const label = (slot: string) => {
  const [unit, tray] = slot.split("-").map(Number);
  if (unit >= 128) return ams === "AMS lite" && !isTower(model) ? "" : "AMS HT";
  if (isTower(model)) return `AMS slot ${tray + 1}`;
  return `${ams === "AMS lite" ? ams : "AMS"} slot ${tray + 1}`;
};

/** The print that's always running: it starts a third of the way in, and begins again when it's done. */
function job() {
  const seconds = data.PRINTING.minutes * 60;
  const done = ((data.now() - opened + seconds * 0.34) % seconds) / seconds;
  return {
    name: "ripple_shade",
    pct: Math.floor(done * 100),
    mins: Math.ceil((1 - done) * data.PRINTING.minutes),
    paused: false,
    preparing: false,
    layer: Math.max(1, Math.round(done * data.PRINTING.layers)),
    layers: data.PRINTING.layers,
    started: data.now() - Math.round(done * seconds),
  };
}

/** The slots the running print uses, and the one it's printing from now: none during a tool change. */
function printing() {
  if (!feeding || fresh) return { uses: [], from: null };
  if (!isTower(model)) return { uses: [feeding], from: feeding };
  const from = printingFrom(feeding, data.now() - opened);
  return {
    uses: (feeding === "0-1" ? ["0-1", "0-2"] : [feeding]).map(slot => slotOn(model, slot)),
    from: from && slotOn(model, from),
  };
}

function state(): State {
  const { uses, from } = printing();
  const shown = spools.map(s => {
    const slot = loadedIn(s.id);
    const in_print = !!slot && uses.includes(slot);
    return { ...s, loaded: slot ? label(slot) : "", in_print };
  });
  const tray = (unit: number, n: number) => {
    const id = `${unit}-${n}`;
    const spool = spools.find(s => s.id === slots[id]);
    const base = {
      id,
      n: n + 1,
      label: label(id),
      spool: spool?.id ?? null,
      tagged: !!spool,
      feeding: id === from,
    };
    if (!spool) return { ...base, loaded: false as const, present: false };
    const { line, type, hex, clear } = spool;
    return { ...base, loaded: true as const, line, type, hex, clear };
  };
  // The demo's own shelf has an AMS HT beside the big one, so picking an HT can't turn that into a second
  const big = ams === "AMS HT" ? "AMS 2 Pro" : ams;
  const four = { id: "0", name: big || "AMS", model: big, humidity: 18, temp: 34, drying: 0 };
  const ht = { id: "128", name: "AMS HT", model: "AMS HT", humidity: 9, temp: 55, drying: 140 };
  const units: AmsUnit[] = [
    { ...four, slots: [0, 1, 2, 3].map(n => tray(0, n)) },
    { ...ht, slots: [tray(128, 0)] },
  ];
  const two = !!modelOf(model)?.nozzles.length;
  // A lite has no readings, and takes no other beside it
  if (isTower(model)) units.splice(0, fresh ? 2 : 1, ownAms(model, tray));
  else if (ams === "AMS lite") units.splice(0, 2, { ...units[0], humidity: null, temp: null });
  // A fresh start has only the one that was picked, and an HT for the second nozzle
  else if (fresh && ams === "AMS HT") units.splice(0, 2, { ...ht, slots: [tray(0, 0)] });
  else if (fresh && !two) units.splice(1);
  if (isTower(model)) for (const unit of units.slice(1)) unit.feeds = "tool1";
  if (two) units.forEach((unit, i) => (unit.feeds = i ? "auxiliary" : "main"));
  const { started: _, ...running } = job();
  return {
    rev,
    low,
    settings,
    site: "",
    local_https: false,
    model,
    spools: shown,
    parts,
    // A fresh start has no printer until one is connected
    printer:
      fresh && !connection
        ? { status: "off" }
        : {
            status: "online",
            units,
            job: fresh || !feeding ? null : running,
            nozzles: two
              ? [
                  { which: "main", size: "0.4", made: "hardened steel" },
                  { which: "auxiliary", size: "0.4", made: "hardened steel" },
                ]
              : isTower(model)
                ? []
                : [{ which: "", size: "0.4", made: "" }],
            ...(isTower(model) && { tools: demoTools(model as ModelId, units[0].slots, from, fittedNow()) }),
            // A P1S has no chamber reading
            live: {
              ...(two ? { main: 220, auxiliary: 140 } : { nozzle: 220 }),
              bed: 60,
              ...(modelOf(model)?.chamber && { chamber: 34 }),
              wifi: -54,
            },
          },
    cloud: signedIn
      ? { status: "ok", error: "", last: data.now() - 240, count: spools.length }
      : { status: "off", error: "", last: 0, count: null },
    care: {
      ...(fresh
        ? { hours: 0, prints: 0, good: 0, kg: 0, meters: 0, month: 0, longest: null, since: null, account: false }
        : {
            hours: 144,
            prints: 51,
            good: 46,
            kg: 3.17,
            meters: 1033,
            month: 144,
            longest: { mins: 764, name: "marble run" },
            since: data.daysAgo(21),
            account: true,
          }),
      tasks: model ? demoJobs(tasks[model], model, ams) : [],
      codes: [],
    },
  };
}

/** The positions with a tool, which in the demo is what the accessories say. */
const fittedNow = () => parts.flatMap(p => (p.kind === "tool" && p.on && p.position ? [p.position] : []));

/** Fills in what follows from everything else: matching spools, the running print and each project's summary. */
function projectList(): ProjectList {
  const { started } = job();
  const running: PrintRun = {
    id: "now",
    name: "ripple_shade",
    started,
    ended: null,
    result: null,
    used: null,
  };
  for (const file of allFiles()) {
    file.prints = file.prints.filter(p => p.id !== "now");
    if (feeding && file.path === data.PRINTING.path) file.prints.unshift(running);
    for (const f of file.filaments) {
      const spool = spools.find(s => s.line === f.line && s.hex[0] === f.hex && s.state !== "finished");
      f.have = spool
        ? {
            color: spool.color,
            hex: spool.hex,
            left: spool.left,
            loaded: loadedIn(spool.id) ? label(loadedIn(spool.id)!) : "",
            ordered: spool.state === "ordered",
          }
        : null;
    }
  }
  for (const p of projects) {
    const versions = p.parts.flatMap(part => part.versions);
    const chosen = versions.find(v => v.drawer) ?? versions.filter(v => v.current).sort((a, b) => b.mtime - a.mtime)[0];
    p.cover = chosen?.sha ?? versions[0]?.sha ?? null;
    p.count = versions.length;
    p.printing = !!feeding && versions.some(v => v.path === data.PRINTING.path);
    p.printed = Math.max(0, ...versions.flatMap(v => v.prints.map(run => run.ended ?? run.started)));
  }
  return { rev: `demo-${rev}`, on: true, ready: true, error: "", projects, loose, prints: [], cloud: 0 };
}

/** What the projects' prints used, and what was printed before them. */
function usage(): Usage {
  if (fresh) return { since: null, lines: [], wins: [] };
  const about = (spool?: Spool) => ({
    line: spool?.line ?? "",
    color: spool?.color ?? "",
    hex: spool?.hex ?? [],
    spool: spool?.id ?? null,
  });
  const cost = (grams: number, spool?: Spool) => {
    const kg = spool?.price ?? settings.kg_price;
    return settings.cost && kg != null ? (grams / 1000) * kg : null;
  };
  const lines = allFiles().flatMap(file =>
    file.prints.flatMap(run =>
      Object.entries(run.used ?? {}).map(([id, grams]) => {
        const spool = spools.find(s => s.id === id);
        const print = {
          at: run.started,
          print: run.id,
          name: run.name,
          file: file.path,
          failed: run.result === "stopped",
        };
        return { ...print, grams, ...about(spool), cost: cost(grams, spool) };
      }),
    ),
  );
  for (const [ago, grams, line, color, file = ""] of data.EARLIER) {
    const spool = spools.find(s => s.line === line && s.color === color);
    const print = { at: data.daysAgo(ago), print: `e${ago}`, name: "", file, failed: false };
    lines.push({ ...print, grams, ...about(spool), cost: cost(grams, spool) });
  }
  for (const { at, grams, id } of byHand) {
    const spool = spools.find(s => s.id === id);
    lines.push({ at, grams, print: "", name: "", file: "", failed: false, ...about(spool), cost: cost(grams, spool) });
  }
  lines.sort((a, b) => a.at - b.at);
  const wins = [71, 20].map(ago => ({
    at: data.daysAgo(ago),
    spool: data.SLOTS["0-1"],
    print: `e${ago}`,
    name: "ripple_shade",
    file: data.PRINTING.path,
  }));
  return { since: lines[0]?.at ?? null, lines, wins };
}

// ── Changes ──

function need<T>(found: T | undefined, what: string): T {
  if (!found) throw new Error(`That ${what} no longer exists`);
  return found;
}
const findSpool = (id: unknown) =>
  need(
    spools.find(s => s.id === id),
    "spool",
  );
const findPart = (id: unknown) =>
  need(
    parts.find(p => p.id === id),
    "accessory",
  );
const findProject = (id: unknown) =>
  need(
    projects.find(p => p.id === id),
    "project",
  );
const findFile = (path: unknown) =>
  need(
    allFiles().find(f => f.path === path),
    "file",
  );
const newId = () => Math.random().toString(16).slice(2, 10);
const today = () => data.dateAgo(0);

/** Copies over the fields that were sent. Empty numbers mean "none". */
function assign(target: object, body: Body, text: string[], numbers: string[]) {
  const into = target as Body;
  for (const field of text) if (field in body) into[field] = String(body[field] ?? "").trim();
  for (const field of numbers) {
    if (!(field in body)) continue;
    const value = body[field] === "" || body[field] === null ? null : Number(body[field]);
    if (value !== null && !(value >= 0)) throw new Error("That needs to be a positive number");
    into[field] = value;
  }
}

function editSpool(body: Body) {
  const old = body.id ? findSpool(body.id) : undefined;
  const spool: Spool = old
    ? { ...old }
    : { ...data.makeSpools(catalog)[0], id: newId(), state: "open", opened: "", note: "", price: null, tagged: false };
  assign(
    spool,
    body,
    ["brand", "line", "type", "color", "place", "link", "note", "opened", "dried"],
    ["tare", "price"],
  );
  for (const field of ["total", "left"] as const) if (Number(body[field]) >= 0) spool[field] = Number(body[field]);
  if (body.hex) spool.hex = (body.hex as string[]).filter(isHex);
  if ("clear" in body) spool.clear = !!body.clear;
  if (body.state && body.state !== spool.state) {
    spool.state = body.state;
    spool.finished = body.state === "finished" ? today() : "";
  }
  if (Number(body.left) > 0) spool.empty = "";
  if (!spool.line) throw new Error("Pick a material first");
  spool.total ||= 1000;
  spool.left = Math.min(spool.left, spool.total);
  if (old) spools[spools.indexOf(old)] = spool;
  else spools.push(spool);
  return { id: spool.id };
}

function editPart(body: Body) {
  const old = body.id ? findPart(body.id) : undefined;
  const part: Part = old ? { ...old } : { ...data.makeParts()[0], id: newId(), kind: "other", on: false, note: "" };
  assign(
    part,
    body,
    ["name", "detail", "place", "link", "note", "size", "material", "surface", "finish"],
    ["low", "price"],
  );
  if (body.kind) part.kind = body.kind;
  if (body.state) part.state = body.state;
  if ("qty" in body) part.qty = Math.max(0, Math.trunc(Number(body.qty) || 0));
  if ("on" in body) part.on = !!body.on;
  if (part.kind === "tool") {
    if ("for_thick" in body) part.for_thick = !!body.for_thick;
    if (body.position) part.position = Number(body.position);
    if (body.fits) part.fits = body.fits;
  }
  part.on = part.on && part.state === "here" && part.qty > 0;
  if (!part.name) throw new Error("Give it a name");
  if (part.on && part.kind === "plate") for (const other of parts) if (other.kind === "plate") other.on = false;
  if (part.on && part.kind === "nozzle" && !old?.on) part.on_at = data.now();
  if (part.kind === "tool") {
    placeTool(parts, part, model, !!body.position);
    if (old) parts[parts.indexOf(old)] = part;
    else parts.push(part);
    forgetHours(parts);
    return { id: part.id };
  }
  const alike = ["kind", "state", "name", "detail", "size", "material", "surface", "finish"] as const;
  const same = old ? undefined : parts.find(x => alike.every(field => x[field] === part[field]));
  if (same) {
    same.qty += part.qty;
    same.on ||= part.on;
    same.on_at = part.on_at ?? same.on_at;
    if (part.on && same.kind === "nozzle") fitHotends(parts, model, same);
    return { id: same.id };
  }
  if (old) parts[parts.indexOf(old)] = part;
  else parts.push(part);
  fitToPrinter(parts, part, model);
  if (part.on && part.kind === "nozzle") fitHotends(parts, model, part);
  return { id: part.id };
}

const actions: Record<string, (body: Body) => object | void> = {
  "/api/spool": editSpool,
  "/api/use": body => {
    const spool = findSpool(body.id);
    const grams = Number(body.grams);
    if (!(grams > 0)) throw new Error("Enter how many grams were used");
    spool.left = Math.max(0, Math.round((spool.left - grams) * 10) / 10);
    byHand.push({ id: spool.id, grams, at: data.now() });
    if (spool.state !== "open") Object.assign(spool, { state: "open", opened: today() });
  },
  "/api/spool/finish": body => {
    const spool = findSpool(body.id);
    Object.assign(spool, { state: "finished", finished: today(), empty: "" });
    const alike = spools.filter(s => s !== spool && s.line === spool.line && s.color === spool.color);
    const count = (...states: Spool["state"][]) => alike.filter(s => states.includes(s.state)).length;
    return { more: count("sealed", "open"), coming: count("ordered") };
  },
  "/api/spool/reopen": body => {
    Object.assign(findSpool(body.id), { state: "open", finished: "" });
  },
  "/api/delete": body => {
    spools = spools.filter(s => s.id !== body.id);
    const slot = loadedIn(body.id);
    if (slot) delete slots[slot];
  },
  "/api/slot": body => {
    const old = loadedIn(body.spool);
    if (old) delete slots[old];
    delete slots[body.slot];
    if (!body.spool) return;
    const spool = findSpool(body.spool);
    slots[body.slot] = spool.id;
    if (spool.state !== "open") Object.assign(spool, { state: "open", opened: today() });
  },
  "/api/settings": body => {
    if ("cost" in body) settings = { ...settings, cost: body.cost === true };
    if ("hide_usage" in body) settings = { ...settings, hide_usage: body.hide_usage === true };
    if ("edge_g" in body) settings = { ...settings, edge_g: Math.max(0, Number(body.edge_g) || 0) };
    if ("kg_price" in body) settings = { ...settings, kg_price: body.kg_price === "" ? null : Number(body.kg_price) };
  },
  "/api/low": body => {
    low = Math.max(0, Number(body.low) || 0);
  },
  "/api/order/arrived": () => {
    const arrived = spools.filter(s => s.state === "ordered");
    for (const spool of arrived) Object.assign(spool, { state: "sealed", note: "" });
    return { arrived: arrived.length };
  },
  "/api/part": editPart,
  "/api/part/use": body => {
    const part = findPart(body.id);
    part.qty = Math.max(0, part.qty - 1);
    part.on = part.on && part.qty > 0;
  },
  "/api/part/delete": body => {
    parts = parts.filter(p => p.id !== body.id);
  },
  "/api/part/arrived": body => {
    for (const part of body.id ? [findPart(body.id)] : parts.filter(p => p.state === "ordered")) part.state = "here";
  },
  "/api/care": body => {
    if (!model) throw new Error("Set up your printer first");
    const picked = model;
    tasks[picked] = tasks[picked].map(t => {
      if (t.id !== body.task) return t;
      if (body.undo) return data.makeTasks(picked).find(fresh => fresh.id === t.id)!;
      const full = t.unit === "days" ? Math.max(t.left ?? 0, 30) : t.unit === "asked" ? null : Number.parseInt(t.every);
      return { ...t, last: body.date ? Date.parse(body.date) / 1000 : data.now(), left: full, count: 0 };
    });
  },
  "/api/project/new": body => {
    const id = String(body.name ?? "").trim();
    if (!id || /[/\\]/.test(id)) throw new Error("Give it a name without slashes");
    if (projects.some(p => p.id.toLowerCase() === id.toLowerCase())) throw new Error("That name is taken");
    projects.unshift(makeProject({ id, status: "idea", age: 0, parts: [] }));
    return { id };
  },
  "/api/project/edit": body => {
    const project = findProject(body.project);
    if (body.name && body.name !== project.id) throw new Error("Renaming is switched off in the demo");
    if (body.status) project.status = body.status;
    if ("notes" in body) project.notes = String(body.notes ?? "");
    if ("secret" in body) project.secret = !!body.secret;
    return { id: project.id };
  },
  "/api/project/file": body => {
    const file = findFile(body.path) as Version;
    if ("note" in body) file.note = String(body.note ?? "");
    if ("result" in body) file.result = body.result;
    if ("current" in body) {
      const part = projects.flatMap(p => p.parts).find(p => p.versions.includes(file));
      for (const sibling of part?.versions ?? []) sibling.current = false;
      file.current = !!body.current;
    }
  },
  "/api/project/favorite": body => {
    const target = body.path ? findFile(body.path) : findProject(body.project);
    target.favorite = !!body.on;
  },
  "/api/project/drawer": body => {
    const file = findFile(body.path);
    const project = findProject(file.path.split("/")[0]);
    for (const version of project.parts.flatMap(p => p.versions)) version.drawer = false;
    file.drawer = body.on ?? true;
  },
  "/api/project/photo": body => {
    const project = findProject(body.project);
    project.photo = project.files.find(f => f.name === body.file)?.shot ?? null;
  },
  // The demo's pictures are ready-made, so there's nothing to keep
  "/api/project/small": () => {},
  "/api/project/preview": () => {},
  // Setup is played out here: nothing typed leaves the page
  "/api/setup/printer": body => {
    const { saved, ...reply } = connectPrinter(body);
    if (saved) {
      if (saved.model !== model) {
        swapPrinter(parts, saved.model, model, used);
        connection = null; // it was the other printer's
      }
      model = saved.model;
      if (isTower(model)) toTower();
      else if (usual) {
        setSlots(usual);
        usual = null;
      }
      connection = saved.connection ?? connection;
      if (amsOf(model).includes(body.ams) && body.ams !== ams) {
        // The demo plays an HT on an X2D's second nozzle, as a printer reporting one would add it
        if (modelOf(model)?.nozzles.length) pickAms(parts, "AMS HT");
        pickAms(parts, (ams = body.ams));
      }
      // After a fresh start, the first connection finds what's loaded
      if (fresh && saved.connection && !spools.length) loadFirstSpools();
    }
    return reply;
  },
  "/api/part/kit": () => {
    const box = boxSpares(parts, model);
    parts.push(...box);
    return { added: box.length };
  },
  "/api/setup/bambu/code": () => {},
  "/api/setup/bambu/login": () => {
    signedIn = true;
    return { spools: spools.length, days: 90 };
  },
};

/** A fetch that answers /api/ itself and passes everything else on to `load`. */
export function demoFetch(load: typeof fetch): typeof fetch {
  const ready = setUp(load);
  const reply = (body: unknown, status = 200) => Response.json(body, { status });

  return async (input, init) => {
    const url = new URL(input instanceof Request ? input.url : input, location.href);
    if (!url.pathname.startsWith("/api/")) return load(input, init);
    await ready;
    try {
      if ((init?.method ?? "GET") === "GET") {
        if (url.pathname === "/api/state") return reply(state());
        if (url.pathname === "/api/setup") return reply({ model, ams, connection, signed_in: signedIn, hint: HINT });
        if (url.pathname === "/api/usage") return reply(usage());
        if (url.pathname === "/api/catalog") return reply(catalog);
        if (url.pathname === "/api/projects") {
          return reply(url.searchParams.get("rev") === `demo-${rev}` ? { same: true } : projectList());
        }
        return reply({ error: OFF }, 404);
      }
      // Only the demo has this: the real server knows nothing of it
      if (url.pathname === "/api/demo/fresh") {
        startFresh();
        rev++;
        return reply({ ok: true });
      }
      if (url.pathname === "/api/demo/scene") {
        const { scene } = JSON.parse(String(init?.body));
        if (!isScene(scene) || fresh) return reply({ error: "Not in this demo" }, 400);
        let spool = spools.find(s => s.id === scenic.id);
        if (!spool) spools.push((spool = { ...scenic })); // it was deleted
        slots[slotOn(model, "0-1")] = scenic.id;
        feeding = playScene(scene, spool, scenic, { its: "0-1", other: "0-3" });
        rev++;
        return reply({ ok: true });
      }
      const action = actions[url.pathname];
      if (!action) return reply({ error: OFF }, 400);
      const result = action(JSON.parse(String(init?.body || "{}")));
      rev++;
      return reply(result ?? { ok: true });
    } catch (e) {
      return reply({ error: e instanceof Error ? e.message : String(e) }, 400);
    }
  };
}
