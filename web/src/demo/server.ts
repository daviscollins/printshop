// Stands in for the server when there's no server: it answers /api/ from data.ts and remembers changes until
// the page is reloaded.
import { kindOf } from "../filament/looks";
import { isHex } from "../lib/color";
import type {
  CareTask,
  CatalogColor,
  Job,
  Difference,
  ModelFile,
  ModelId,
  Part,
  Piece,
  PrinterDesk,
  PrintRun,
  Project,
  ProjectFile,
  ProjectList,
  Settings,
  SetupView,
  Spool,
  SavedLook,
  ServerState,
  Update,
  UpdateProgress,
  UpdateStep,
  UpdatesView,
  Usage,
  AmsUnit,
} from "../types";
import { amsOf, modelOf } from "../lib/models";
import { isRunning } from "../lib/updates";
import assets from "./assets.json";
import * as data from "./data";
import {
  atPlace,
  nameFor,
  newPlace,
  pickAmsAt,
  placeFor,
  putAway,
  spares,
  swapAt,
  takeBack,
  trim,
  type Place,
} from "./places";
import { isScene, playScene } from "./scenarios";
import { demoTools, fillTower, isTower, ownAms, printingFrom, slotOn } from "./rack";
import { connectPrinter, demoJobs, HINT, fitHotends, fitToPrinter, forgetHours, parseHours, placeTool } from "./setup";

type Body = Record<string, any>;

const OFF = "That's switched off in the demo";
const ASSETS: Record<string, { sha: string; size: number }> = assets;

let catalog: CatalogColor[];
let spools: Spool[];
/** What was saved about how filaments look. */
let looks: Record<string, SavedLook> = {};
let parts: Part[];
let projects: Project[];
let loose: ProjectFile[];
/** Prints that aren't known to be of any file. */
let unmatched: PrintRun[];
/** {where a file is now: where it was made}, for those that were moved here. */
const moved = new Map<string, string>();
let low = 150;
let settings: Settings = {
  cost: true,
  kg_price: 22.99,
  edge_g: 30,
  hide_usage: false,
  check_updates: true,
  move_projects: false,
};
let rev = 1;
/** Whether the made-up release has been found, and looked at. */
let updateFound = false;
let updateSeen = false;
let updateChecked = 0;
/** When the pretend installation began, or 0. It's played by the clock. */
let updateStarted = 0;
let updateFails = false;
/** The page reloads once it's "installed", so that's remembered until another scene is picked. */
const INSTALLED = "demoInstalled";
const isInstalled = () => !!globalThis.sessionStorage?.getItem(INSTALLED);
/** Seconds after the start at which each step begins. */
const PLAY: [number, UpdateStep][] = [
  [0, "checking"],
  [2, "downloading"],
  [4, "preparing"],
  [8, "switching"],
];
const BACK = 13;
/** The demo's own printer, which is there from the start. */
const ours = (): Place => ({
  ...newPlace("first"),
  name: "P2S",
  model: "P2S",
  ams: "AMS 2 Pro",
  connection: { ip: "192.168.1.20", serial: "22E8AJ000000000", has_code: true },
  slots: { ...data.SLOTS },
  feeding: data.PRINT_SLOT,
  print: data.PRINTING,
  used: new Set(["P2S"]),
  isNew: false,
});
let places: Place[] = [ours()];
/** The ones that were removed, the latest last. */
let gone: Place[] = [];
let signedIn = true;
/** Showing printshop as it is right after installing. */
let fresh = false;
/** What was taken off with "Used some". */
const byHand: { id: string; grams: number; at: number }[] = [];
/** The spool the scenes are about, as it was. */
let scenic: Spool;
const opened = data.now();

/** Hours of the made-up prints on the demo's own printer. */
const KNOWN = 144;
/** The new printer that signing in brings them to, and when they're all in. */
let imported = { place: "", at: 0 };
const PRINTS_TAKE = 6000; // ms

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
function usedBy({ file, filaments }: data.DemoFile): PrintRun["used"] {
  const grams = Math.round((30 + ((file.length * 37) % 70)) / filaments.length);
  const from = filaments.flatMap(([line, hex]) => spools.find(s => s.line === line && s.hex[0] === hex) ?? []);
  return from.length === filaments.length ? Object.fromEntries(from.map(s => [s.id, grams])) : null;
}

/** The project a file is in, going by its path: the demo's have no folders inside. */
const projectOf = (path: string) => path.slice(0, Math.max(0, path.lastIndexOf("/")));
const baseOf = (path: string) => path.slice(path.lastIndexOf("/") + 1);
/** Where a file is now that was made at this path. */
const now = (path: string) => [...moved].find(([, made]) => made === path)?.[0] ?? path;

/** Gives a file another path. */
function relocate(file: ProjectFile, to: string) {
  const made = moved.get(file.path) ?? file.path;
  moved.delete(file.path);
  if (made !== to) moved.set(to, made);
  for (const found of differences.values()) if (found.from === file.path) found.from = to;
  if (file.shot) file.shot.path = to;
  file.path = to;
}

/** Where a project goes: in a group, which may be new, or at the top. */
function placeOfNew(body: Body, name: string) {
  const inside = [body.group, body.new_group, name].map(part => String(part ?? "").trim()).filter(Boolean);
  const id = inside.join("/");
  if (!name || [name, body.new_group ?? ""].some(part => /[/\\]/.test(String(part)))) {
    throw new Error("Give it a name without slashes");
  }
  const isTaken = (path: string) =>
    projects.some(
      p => p.id.toLowerCase() === path.toLowerCase() || p.id.toLowerCase().startsWith(path.toLowerCase() + "/"),
    );
  if (isTaken(id) || (body.new_group && isTaken(inside.slice(0, -1).join("/")))) {
    throw new Error("There's already a project with that name");
  }
  return id;
}

const stemOf = (f: ProjectFile) => f.name.replace(/\.\w+$/, "").replaceAll("_", " ");

/** What each file differs in, and the path of the file it was compared with. */
const differences = new Map<ModelFile, { from: string; list: Difference[] }>();

/** Puts a piece's files in order after a change, and says what each is called in it. */
function arrange(piece: Piece) {
  piece.files.sort((a, b) => b.mtime - a.mtime);
  const marked = piece.files.length > 1 ? piece.files.find(f => f.current) : undefined;
  piece.front = (marked ?? piece.files.find(f => f.result !== "failed") ?? piece.files[0]).path;
  for (const f of piece.files) {
    const name = stemOf(f);
    f.current = f === marked;
    f.label = (name.startsWith(piece.name + " ") && name.slice(piece.name.length + 1)) || name;
  }
  piece.files.forEach((f, i) => {
    const before = piece.files[i + 1];
    const found = differences.get(f);
    f.changes = found && found.from === before?.path ? { than: before.label, list: found.list } : null;
  });
  if (marked) piece.files = [marked, ...piece.files.filter(f => f !== marked)];
  return piece;
}

function makeProject({ id, status, notes = "", favorite = false, age, pieces }: data.DemoProject): Project {
  const made = pieces.map(([name, sent]) => {
    const files = sent.map<ModelFile>((v, i) => ({
      ...fileAt(`${id}/${v.file}`, "model", age + (sent.length - 1 - i)),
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
      label: "",
      current: !!v.current,
      changes: null,
    }));
    sent.forEach((v, i) => {
      if (v.changes) differences.set(files[i], { from: files[i - 1].path, list: v.changes });
    });
    return arrange({ name, files, front: "" });
  });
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
    pieces: made,
    files,
    removed: [],
    cover: null,
    photo: files[0]?.shot ?? null,
    picture: null,
    mtime: data.daysAgo(age),
    count: made.reduce((n, p) => n + p.files.length, 0),
    printing: false,
    won: id === projectOf(data.PRINTING.path),
    printed: 0,
  };
}

async function setUp(load: typeof fetch) {
  catalog = await (await load("/catalog.json")).json();
  spools = data.makeSpools(catalog);
  looks = {};
  scenic = { ...spools.find(s => s.id === data.SLOTS[data.PRINT_SLOT])! };
  parts = data.makeParts();
  for (const p of parts) if (p.on) p.in_use = { first: 1 };
  projects = data.PROJECTS.map(makeProject);
  unmatched = [data.UNMATCHED];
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
  places = [];
  gone = [];
  signedIn = false;
  imported = { place: "", at: 0 };
  spools = [];
  looks = {};
  parts = [];
  projects = [];
  unmatched = [];
  loose = [];
}

/** A printer's jobs. On one that's new nothing has been done or printed, so every job is its whole interval away. */
function tasksOf(place: Place): CareTask[] {
  if (!place.model) return [];
  return (place.tasks[place.model] ??= data.makeTasks(place.model).map(task => {
    if (!place.isNew || task.left == null) return task;
    const number = Number.parseInt(task.every) || 1;
    const each = task.unit !== "days" ? 1 : task.every.includes("month") ? 30 : task.every.includes("week") ? 7 : 1;
    return { ...task, last: 0, from: data.now(), left: number * each, count: 0 };
  }));
}

/** A few spools in the AMS, as a first connection would report them. */
function loadFirstSpools(place: Place) {
  const loaded = Object.entries(data.SLOTS).filter(([slot]) => slot.startsWith("0-"));
  spools = data.makeSpools(catalog).filter(s => loaded.some(([, id]) => id === s.id));
  if (isTower(place.model)) {
    const more = data.makeSpools(catalog).filter(s => s.state === "open" && !spools.some(x => x.id === s.id));
    spools.push(...more.slice(0, 3));
  }
  place.slots = Object.fromEntries(loaded);
  place.usual = null;
  if (isTower(place.model)) toTower(place);
}

/** What a printer that was added has in it: spools from the shelf, and new ones if there are too few. */
function loadFromShelf(place: Place) {
  const wanted = isTower(place.model) ? modelOf(place.model)!.tools - 2 : 4;
  const isFree = (s: Spool) => s.state === "open" && !loadedIn(s.id) && s.left > 100;
  if (spools.filter(isFree).length < wanted) {
    const more = data.makeSpools(catalog).filter(s => isFree(s) && !spools.some(x => x.id === s.id));
    spools.push(...more.slice(0, wanted));
  }
  const unit = isTower(place.model) ? slotOn(place.model, "0-0").split("-")[0] : "0";
  const picked = spools.filter(isFree).slice(0, wanted);
  place.slots = Object.fromEntries(picked.map((s, n) => [`${unit}-${n}`, s.id]));
  if (fresh) return;
  const next = data.MORE_PRINTS.find(print => !places.some(p => p.print?.path === print.path));
  if (next) Object.assign(place, { print: next, feeding: data.PRINT_SLOT });
}

/** Moves the spools to the printer's own AMS, with a few more from the shelf. */
function toTower(place: Place) {
  place.usual ??= { ...place.slots };
  const taken = places.flatMap(p => Object.values(p === place ? place.usual! : p.slots));
  const more = spools.filter(s => s.state === "open" && !taken.includes(s.id)).map(s => s.id);
  place.slots = fillTower(place.model, place.usual, more);
}

// ── What the page asks for ──

const modelsIn = (p: Project) => p.pieces.flatMap(piece => piece.files);
const allFiles = () => [...projects.flatMap(p => [...modelsIn(p), ...p.files]), ...loose];
/** Which printer a spool is in, and which slot of it. */
function loadedIn(id: string) {
  for (const place of places) {
    const slot = Object.keys(place.slots).find(slot => place.slots[slot] === id);
    if (slot) return { place, slot };
  }
}
/** Takes a spool out of wherever it is. */
function unload(id: string) {
  const at = loadedIn(id);
  if (at) delete at.place.slots[at.slot];
}
const label = ({ ams, model }: Place, slot: string) => {
  const [unit, tray] = slot.split("-").map(Number);
  if (unit >= 128) return ams === "AMS lite" && !isTower(model) ? "" : "AMS HT";
  if (isTower(model)) return `AMS slot ${tray + 1}`;
  return `${ams === "AMS lite" ? ams : "AMS"} slot ${tray + 1}`;
};
/** Where a spool is, with the printer's name if there are several. */
function whereIs(id: string) {
  const at = loadedIn(id);
  const text = at ? label(at.place, at.slot) : "";
  return text && places.length > 1 ? `${at!.place.name}, ${text}` : text;
}

/** The print that's always running on a printer. */
function job({ print, feeding }: Place) {
  if (!print || !feeding || fresh) return null;
  const seconds = print.minutes * 60;
  const done = ((data.now() - opened + seconds * print.done) % seconds) / seconds;
  return {
    name: baseOf(print.path).replace(/\.3mf$/, "") + (print.plate ? `_plate_${print.plate}` : ""),
    pct: Math.floor(done * 100),
    mins: Math.ceil((1 - done) * print.minutes),
    paused: false,
    preparing: false,
    layer: Math.max(1, Math.round(done * print.layers)),
    layers: print.layers,
    plate: print.plate ?? 0,
    started: data.now() - Math.round(done * seconds),
  };
}

/** The slots the running print uses, and the one it's printing from now: none during a tool change. */
function printing({ feeding, model }: Place) {
  if (!feeding || fresh) return { uses: [], from: null };
  if (!isTower(model)) return { uses: [feeding], from: feeding };
  const from = printingFrom(feeding, data.now() - opened);
  return {
    uses: (feeding === data.PRINT_SLOT ? [data.PRINT_SLOT, data.NEXT_SLOT] : [feeding]).map(slot =>
      slotOn(model, slot),
    ),
    from: from && slotOn(model, from),
  };
}

function updateProgress(): UpdateProgress | null {
  const ends = { id: "3f9a01bc", from: data.VERSION, to: data.RELEASES[0].version, reason: "", at: data.now() };
  if (isInstalled()) return { ...ends, step: "installed" };
  if (!updateStarted) return null;
  const since = data.now() - updateStarted;
  if (since >= BACK && updateFails) return { ...ends, step: "put-back", reason: "no-start" };
  return { ...ends, step: PLAY.findLast(([from]) => since >= from)?.[1] ?? "checking" };
}

/** printshop is away while it restarts. */
function playRestart() {
  if (!updateStarted) return;
  const since = data.now() - updateStarted;
  if (since > 8.5 && since < BACK) throw new Error("Restarting");
  if (since < BACK || updateFails) return;
  globalThis.sessionStorage?.setItem(INSTALLED, "1");
  updateStarted = 0;
}

const hasUpdate = () => updateFound && !isInstalled();
const updateState = (): Update => ({
  version: isInstalled() ? data.RELEASES[0].version : data.VERSION,
  release: true,
  newest: hasUpdate() ? data.RELEASES[0].version : "",
  notice: hasUpdate() && !updateSeen,
  progress: updateProgress(),
});

const updatesView = (): UpdatesView => ({
  tried: updateChecked || opened - 3600,
  worked: updateChecked || opened - 3600,
  releases: hasUpdate() ? data.RELEASES : [],
  install: !hasUpdate() ? "current" : isRunning(updateProgress()) ? "running" : "yes",
  commands: ["cd ~/printshop", "git pull", "./setup.sh"],
});

function state(): ServerState {
  const shown = spools.map(s => {
    const at = loadedIn(s.id);
    return {
      ...s,
      look: looks[kindOf(s)],
      loaded: whereIs(s.id),
      loaded_in: at?.place.id ?? "",
      in_print: !!at && printing(at.place).uses.includes(at.slot),
    };
  });
  return {
    rev,
    low,
    settings,
    site: "",
    local_https: false,
    spools: shown,
    looks,
    parts,
    printers: places.map(deskOf),
    cloud: signedIn
      ? { status: "ok", error: "", last: data.now() - 240, count: spools.length, reading: Date.now() < imported.at }
      : { status: "off", error: "", last: 0, count: null, reading: false },
    update: updateState(),
  };
}

function deskOf(place: Place): PrinterDesk {
  const { model, ams, slots, connection, isNew } = place;
  const { from } = printing(place);
  /** With nothing beside the AMS that was picked. */
  const plain = fresh || isNew;
  const tray = (unit: number, n: number) => {
    const id = `${unit}-${n}`;
    const spool = spools.find(s => s.id === slots[id]);
    const base = {
      id,
      n: n + 1,
      label: label(place, id),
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
  if (isTower(model)) units.splice(0, plain ? 2 : 1, ownAms(model, tray));
  else if (ams === "AMS lite") units.splice(0, 2, { ...units[0], humidity: null, temp: null });
  // One that was just set up has only what was picked, and an HT for the second nozzle
  else if (plain && ams === "AMS HT") units.splice(0, 2, { ...ht, slots: [tray(0, 0)] });
  else if (plain && !two) units.splice(1);
  if (isTower(model)) for (const unit of units.slice(1)) unit.feeds = "tool1";
  if (two) units.forEach((unit, i) => (unit.feeds = i ? "auxiliary" : "main"));
  const { started: _, ...running } = job(place) ?? {};
  const reading = place.readings[model as ModelId] ?? null;
  return {
    id: place.id,
    name: place.name,
    model,
    last: null,
    // One that was just picked says nothing until it's connected
    printer:
      plain && !connection
        ? { status: "off" }
        : {
            status: "online",
            units,
            job: "pct" in running ? (running as Job) : null,
            nozzles: two
              ? [
                  { which: "main", size: "0.4", made: "hardened steel" },
                  { which: "auxiliary", size: "0.4", made: "hardened steel" },
                ]
              : isTower(model)
                ? []
                : [{ which: "", size: "0.4", made: "" }],
            ...(isTower(model) && { tools: demoTools(model as ModelId, units[0].slots, from, fittedAt(place)) }),
            // A P1S has no chamber reading
            live: {
              ...(two ? { main: 220, auxiliary: 140 } : { nozzle: 220 }),
              bed: 60,
              ...(modelOf(model)?.chamber && { chamber: 34 }),
              wifi: -54,
            },
          },
    care: {
      ...(plain && !(imported.place === place.id && Date.now() >= imported.at)
        ? {
            hours: reading?.hours ?? 0,
            known: 0,
            prints: 0,
            good: 0,
            kg: 0,
            meters: 0,
            month: 0,
            longest: null,
            since: null,
            account: false,
          }
        : {
            hours: reading?.hours ?? KNOWN,
            known: KNOWN,
            prints: 51,
            good: 46,
            kg: 3.17,
            meters: 1033,
            month: 144,
            longest: { mins: 764, name: "marble run" },
            since: data.daysAgo(21),
            account: true,
          }),
      reading,
      tasks: model ? demoJobs(tasksOf(place), model, ams).map(t => countAll(t, reading?.hours)) : [],
      codes: [],
    },
  };
}

/** A job by hours that was never logged counts all of the printer's, once those are known. */
function countAll(task: CareTask, hours: number | undefined): CareTask {
  if (task.unit !== "hours" || task.last || hours === undefined) return task;
  return { ...task, all: true, count: Math.floor(hours), left: Math.ceil(Number.parseInt(task.every) - hours) };
}

/** The positions with a tool, which in the demo is what the accessories say. */
const fittedAt = ({ id }: Place) =>
  parts.flatMap(p => (p.kind === "tool" && p.in_use?.[id] && p.position ? [p.position] : []));

/** Fills in what follows from everything else: matching spools, the running print and each project's summary. */
function projectList(): ProjectList {
  const running = new Map<string, PrintRun>();
  for (const place of places) {
    const doing = job(place);
    if (!doing) continue;
    const { name, started } = doing;
    const id = `now-${place.id}`;
    running.set(now(place.print!.path), { id, name, printer: place.id, started, ended: null, result: "", used: null });
  }
  for (const file of allFiles()) {
    file.prints = file.prints.filter(p => p.ended);
    const current = running.get(file.path);
    if (current) file.prints.unshift(current);
    for (const f of file.filaments) {
      const colors = (s: Spool) => looks[kindOf(s)]?.hex ?? s.hex;
      const spool = spools.find(s => s.line === f.line && colors(s)[0] === f.hex && s.state !== "finished");
      f.have = spool
        ? {
            id: spool.id,
            color: spool.color,
            hex: colors(spool),
            left: spool.left,
            loaded: whereIs(spool.id),
            ordered: spool.state === "ordered",
          }
        : null;
    }
  }
  for (const p of projects) {
    const files = modelsIn(p);
    p.pieces.sort((a, b) => b.files[0].mtime - a.files[0].mtime);
    p.cover = (files.find(f => f.drawer) ?? files.find(f => f.path === p.pieces[0].front))?.sha ?? null;
    p.count = files.length;
    p.printing = files.some(v => running.has(v.path));
    p.printed = Math.max(0, ...files.flatMap(v => v.prints.map(run => run.ended ?? run.started)));
  }
  return {
    rev: `demo-${rev}`,
    on: true,
    ready: true,
    error: "",
    projects,
    loose,
    prints: unmatched,
    cloud: 0,
    deep: [],
  };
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
          project: projectOf(file.path),
          failed: run.result === "stopped",
        };
        return { ...print, grams, ...about(spool), cost: cost(grams, spool) };
      }),
    ),
  );
  for (const [ago, grams, line, color, made = ""] of data.EARLIER) {
    const file = now(made);
    const spool = spools.find(s => s.line === line && s.color === color);
    const print = { at: data.daysAgo(ago), print: `e${ago}`, name: "", file, project: projectOf(file), failed: false };
    lines.push({ ...print, grams, ...about(spool), cost: cost(grams, spool) });
  }
  for (const { at, grams, id } of byHand) {
    const spool = spools.find(s => s.id === id);
    const print = { at, print: "", name: "", file: "", project: "", failed: false };
    lines.push({ ...print, grams, ...about(spool), cost: cost(grams, spool) });
  }
  lines.sort((a, b) => a.at - b.at);
  const wins = [71, 20].map(ago => ({
    at: data.daysAgo(ago),
    spool: data.SLOTS[data.PRINT_SLOT],
    print: `e${ago}`,
    name: "ripple_vase",
    file: now(data.PRINTING.path),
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
const pieceOf = (file: ModelFile) =>
  need(
    projects.flatMap(p => p.pieces).find(p => p.files.includes(file)),
    "piece",
  );
/** The name, or one with a number if another piece has it. */
function freeName(name: string, { pieces }: Project) {
  for (let n = 1; ; n++) {
    const free = n > 1 ? `${name} ${n}` : name;
    if (!pieces.some(p => p.name.toLowerCase() === free.toLowerCase())) return free;
  }
}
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
  if ("refill" in body) spool.refill = !!body.refill;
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
  const kind = kindOf(spool);
  if (body.look) looks[kind] = body.look;
  else if (body.reset) {
    delete looks[kind];
    if (body.hex)
      for (const other of spools)
        if (kindOf(other) === kind) Object.assign(other, { hex: spool.hex, clear: spool.clear });
  }
  return { id: spool.id };
}

/** Spares that aren't the same on every printer, as models.SPECIFIC_SPARES has them. */
const SPECIFIC = ["Silicone sock", "Filament cutter", "Nozzle wiping pad", "Purge wiper"];

function editPart(body: Body, model: string) {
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
  if (body.for_models) part.for_models = body.for_models;
  else if ("for_models" in body) delete part.for_models;
  if (part.kind === "tool") {
    if ("for_thick" in body) part.for_thick = !!body.for_thick;
    if (body.position) part.position = Number(body.position);
    if (body.fits) part.fits = body.fits;
  }
  // As accessories.stamp
  if (!old && part.kind === "care" && SPECIFIC.includes(part.name)) part.fits = model as ModelId;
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
    unload(body.id);
  },
  "/api/slot": body => {
    const place = placeFor(places, body.printer);
    delete place.slots[body.slot];
    if (!body.spool) return;
    const spool = findSpool(body.spool);
    unload(spool.id);
    place.slots[body.slot] = spool.id;
    if (spool.state !== "open") Object.assign(spool, { state: "open", opened: today() });
  },
  "/api/settings": body => {
    if ("cost" in body) settings = { ...settings, cost: body.cost === true };
    if ("check_updates" in body) settings = { ...settings, check_updates: body.check_updates === true };
    if ("move_projects" in body) settings = { ...settings, move_projects: body.move_projects === true };
    if ("hide_usage" in body) settings = { ...settings, hide_usage: body.hide_usage === true };
    if ("edge_g" in body) settings = { ...settings, edge_g: Math.max(0, Number(body.edge_g) || 0) };
    if ("kg_price" in body) settings = { ...settings, kg_price: body.kg_price === "" ? null : Number(body.kg_price) };
  },
  "/api/updates/check": () => {
    updateFound = true; // so there's something to see
    updateChecked = data.now();
    return updatesView();
  },
  "/api/updates/install": () => {
    updateStarted = data.now();
    return { id: "3f9a01bc" };
  },
  "/api/updates/seen": () => {
    updateSeen = true;
  },
  "/api/low": body => {
    low = Math.max(0, Number(body.low) || 0);
  },
  "/api/order/arrived": () => {
    const arrived = spools.filter(s => s.state === "ordered");
    for (const spool of arrived) Object.assign(spool, { state: "sealed", note: "" });
    return { arrived: arrived.length };
  },
  "/api/part": body => {
    const place = places.length ? placeFor(places, body.printer) : newPlace("");
    return atPlace(parts, place.id, () => editPart(body, place.model));
  },
  "/api/part/use": body => {
    const part = findPart(body.id);
    part.qty = Math.max(0, part.qty - 1);
    trim(part, placeFor(places, body.printer).id);
  },
  "/api/part/delete": body => {
    parts = parts.filter(p => p.id !== body.id);
  },
  "/api/part/arrived": body => {
    for (const part of body.id ? [findPart(body.id)] : parts.filter(p => p.state === "ordered")) part.state = "here";
  },
  "/api/care": body => {
    const place = placeFor(places, body.printer);
    const picked = place.model as ModelId;
    place.tasks[picked] = tasksOf(place).map(t => {
      if (t.id !== body.task) return t;
      if (body.undo) return data.makeTasks(picked).find(fresh => fresh.id === t.id)!;
      const full = t.unit === "days" ? Math.max(t.left ?? 0, 30) : t.unit === "asked" ? null : Number.parseInt(t.every);
      return { ...t, last: body.date ? Date.parse(body.date) / 1000 : data.now(), left: full, count: 0 };
    });
  },
  "/api/project/new": body => {
    const id = placeOfNew(body, String(body.name ?? "").trim());
    projects.unshift(makeProject({ id, status: "idea", age: 0, pieces: [] }));
    return { id };
  },
  "/api/project/edit": body => {
    const project = findProject(body.project);
    if (body.status) project.status = body.status;
    if ("notes" in body) project.notes = String(body.notes ?? "");
    if ("secret" in body) project.secret = !!body.secret;
    const isMoved = "group" in body || "new_group" in body;
    const isRenamed = body.name && body.name !== baseOf(project.id);
    if (isMoved || isRenamed) {
      const where = isMoved ? body : { group: projectOf(project.id) };
      const id = placeOfNew(where, String(body.name ?? baseOf(project.id)).trim());
      for (const file of [...modelsIn(project), ...project.files]) relocate(file, `${id}/${file.name}`);
      if (project.photo) project.photo = project.files.find(f => f.shot?.key === project.photo!.key)?.shot ?? null;
      project.pieces.forEach(arrange);
      project.id = id;
    }
    return { id: project.id };
  },
  "/api/project/move": body => {
    const file = need(
      loose.find(f => f.path === body.path),
      "file",
    );
    const project = findProject(body.project);
    loose = loose.filter(f => f !== file);
    relocate(file, `${project.id}/${file.name}`);
    const model: ModelFile = { ...file, label: "", current: false, changes: null };
    project.pieces.push(arrange({ name: freeName(stemOf(file), project), files: [model], front: "" }));
    return { id: project.id };
  },
  "/api/project/convert": body => {
    const project = findProject(body.project);
    const made = (body.parts as { name: string; files: string[] }[]).map(({ name, files }, at) => {
      const id = `${project.id}/${name}`;
      const paths = files.map(file => `${project.id}/${file}`);
      const pieces = project.pieces
        .map(piece => ({ ...piece, files: piece.files.filter(f => paths.includes(f.path)) }))
        .filter(piece => piece.files.length);
      const others = at ? [] : project.files;
      for (const file of [...pieces.flatMap(piece => piece.files), ...others]) relocate(file, `${id}/${file.name}`);
      pieces.forEach(arrange);
      return { ...project, id, pieces, files: others, removed: [], photo: at ? null : project.photo };
    });
    projects.splice(projects.indexOf(project), 1, ...made);
    return { id: project.id };
  },
  "/api/project/print": body => {
    const run = need(
      unmatched.find(p => p.id === body.id),
      "print",
    );
    unmatched = unmatched.filter(p => p !== run);
    if (body.path) findFile(body.path).prints.push(run);
  },
  "/api/project/file": body => {
    const file = findFile(body.path) as ModelFile;
    if ("note" in body) file.note = String(body.note ?? "");
    if ("result" in body) file.result = body.result;
    if ("current" in body) {
      const piece = pieceOf(file);
      for (const sibling of piece.files) sibling.current = false;
      file.current = !!body.current;
      arrange(piece);
    }
  },
  "/api/project/piece": body => {
    const file = findFile(body.path) as ModelFile;
    const project = findProject(projectOf(file.path));
    const old = pieceOf(file);
    if ("name" in body) {
      const name = String(body.name ?? "").trim();
      if (!name) throw new Error("Give the piece a name");
      const same = project.pieces.find(p => p !== old && p.name.toLowerCase() === name.toLowerCase());
      old.name = name;
      if (same) old.files.push(...same.files);
      project.pieces = project.pieces.filter(p => p !== same);
      arrange(old);
      return;
    }
    const to = body.join
      ? pieceOf(findFile(body.join) as ModelFile)
      : { name: freeName(stemOf(file), project), files: [], front: "" };
    if (to === old || (!body.join && old.files.length === 1)) return;
    if (!body.join) project.pieces.push(to);
    old.files = old.files.filter(f => f !== file);
    if (to.files.some(f => f.current)) file.current = false;
    to.files.push(file);
    project.pieces = project.pieces.filter(p => p.files.length);
    for (const piece of [old, to]) if (piece.files.length) arrange(piece);
  },
  "/api/project/favorite": body => {
    const target = body.path ? findFile(body.path) : findProject(body.project);
    target.favorite = !!body.on;
  },
  "/api/project/drawer": body => {
    const file = findFile(body.path);
    const project = findProject(projectOf(file.path));
    for (const other of modelsIn(project)) other.drawer = false;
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
    const adds = body.printer === "new" || !places.length;
    const serial = String(body.serial ?? "")
      .trim()
      .toUpperCase();
    const back = adds
      ? gone.findLast(p => (serial ? p.connection?.serial === serial : p.model === body.model))
      : undefined;
    const isFirst = !places.length && !gone.some(p => p.id === "first");
    const place = back ?? (adds ? newPlace(isFirst ? "first" : newId()) : placeFor(places, body.printer));
    const taken = serial && places.find(p => p !== place && p.connection?.serial === serial);
    if (taken) throw new Error(`That's your ${taken.name}, which is already set up`);
    const { saved, ...reply } = connectPrinter(body);
    if (!saved) return reply;
    if (back) returnPlace(back);
    else if (adds) places.push(place);
    atPlace(parts, place.id, () => {
      if (saved.model !== place.model) {
        if (!place.name || place.name.startsWith(place.model)) place.name = nameFor(places, place, saved.model);
        swapAt(parts, place, saved.model);
        place.connection = null; // it was the other printer's
        place.model = saved.model;
        if (isTower(place.model)) toTower(place);
        else if (place.usual) Object.assign(place, { slots: place.usual, usual: null });
      }
      if (amsOf(place.model).includes(body.ams) && body.ams !== place.ams)
        pickAmsAt(parts, place, (place.ams = body.ams));
    });
    if (saved.connection) {
      place.connection = saved.connection;
      // The first connection finds what's loaded
      if (fresh && !spools.length) loadFirstSpools(place);
      else if (place.isNew && !place.print && !Object.values(place.slots).some(id => spools.some(s => s.id === id)))
        loadFromShelf(place);
    }
    return { ...reply, printer: place.id };
  },
  "/api/setup/printer/name": body => {
    const place = placeFor(places, body.printer);
    const name = String(body.name ?? "")
      .trim()
      .replace(/\s+/g, " ");
    if (!name) throw new Error("Give the printer a name");
    if (name.length > 30) throw new Error("Use a name of up to 30 characters");
    if (places.some(p => p !== place && p.name.toLowerCase() === name.toLowerCase()))
      throw new Error(`You already have a printer called ${name}`);
    place.name = name;
  },
  "/api/setup/printer/hours": body => {
    const place = placeFor(places, body.printer);
    const typed = String(body.hours).trim();
    const model = place.model as ModelId;
    if (!typed) {
      delete place.readings[model];
      return { saved: true };
    }
    const hours = parseHours(typed);
    const known = deskOf(place).care?.known ?? 0;
    if (hours < known && !body.sure) return { saved: false, known };
    place.readings[model] = { hours, at: data.now() };
    return { saved: true };
  },
  "/api/setup/printer/remove": body => removePlace(placeFor(places, body.printer)),
  "/api/part/kit": body => {
    const place = placeFor(places, body.printer);
    const box = spares(parts, place);
    parts.push(...box);
    return { added: box.length };
  },
  "/api/setup/bambu/code": () => {},
  "/api/setup/bambu/login": () => {
    signedIn = true;
    if (fresh && places.length) imported = { place: places[0].id, at: Date.now() + PRINTS_TAKE };
    return { spools: spools.length, days: 90 };
  },
};

/** What the scene with two printers adds. */
const SECOND = {
  printer: "new",
  model: "A1 mini",
  ams: "AMS lite",
  ip: "192.168.1.21",
  serial: "0300AA000000000",
  code: "12345678",
};

function removePlace(place: Place) {
  putAway(parts, place);
  places = places.filter(p => p !== place);
  gone.push(place);
}

function returnPlace(place: Place) {
  gone = gone.filter(p => p !== place);
  takeBack(parts, places, place);
  if (place.id === "first") places.unshift(place);
  else places.push(place);
}

/** Back to the demo's own printer. */
function removeAdded() {
  places.filter(p => p.id !== "first").forEach(removePlace);
  gone = gone.filter(p => p.id === "first");
}

const setupView = (): SetupView => ({
  printers: places.map(({ id, name, model, ams, connection }) => ({ id, name, model, ams, connection })),
  signed_in: signedIn,
  hint: HINT,
});

/** A fetch that answers /api/ itself and passes everything else on to `load`. */
export function demoFetch(load: typeof fetch): typeof fetch {
  const ready = setUp(load);
  const reply = (body: unknown, status = 200) => Response.json(body, { status });

  return async (input, init) => {
    const url = new URL(input instanceof Request ? input.url : input, location.href);
    // A file that was moved here is still served from where it was made
    const made =
      url.pathname.startsWith("/file/") && moved.get(decodeURIComponent(url.pathname.slice("/file/".length)));
    if (made) return load("/file/" + made.split("/").map(encodeURIComponent).join("/"), init);
    if (!url.pathname.startsWith("/api/")) return load(input, init);
    await ready;
    try {
      if ((init?.method ?? "GET") === "GET") {
        playRestart();
        if (url.pathname === "/api/state") return reply(state());
        if (url.pathname === "/api/setup") return reply(setupView());
        if (url.pathname === "/api/usage") return reply(usage());
        if (url.pathname === "/api/updates") return reply(updatesView());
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
        // The scenes are about the demo's own printer, so it's back if it was removed
        const ownPlace = gone.find(p => p.id === "first");
        if (ownPlace) returnPlace(ownPlace);
        const [first] = places;
        if (scene === "standard") removeAdded();
        unload(scenic.id);
        first.slots[slotOn(first.model, data.PRINT_SLOT)] = scenic.id;
        first.feeding = playScene(scene, spool, scenic, { its: data.PRINT_SLOT, other: data.NEXT_SLOT });
        first.print = scene === "plate" ? data.SECOND_PLATE : data.PRINTING;
        updateFails = scene === "updateFails";
        updateFound = scene === "update" || updateFails;
        updateSeen = false;
        updateStarted = 0;
        globalThis.sessionStorage?.removeItem(INSTALLED);
        if (scene === "printers" && places.length < 2) actions["/api/setup/printer"](SECOND);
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
