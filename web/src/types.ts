// The shape of what the server sends. Keep in step with server/rules/src/view: nothing checks that by itself.

export type PartKind = "gear" | "plate" | "nozzle" | "tool" | "care" | "other";
export type Surface = "" | "smooth" | "textured" | "holographic";

/** Anything that isn't filament: the printer, AMS units, plates, hotends and spares. */
export interface Part {
  id: string;
  kind: PartKind;
  name: string;
  detail: string;
  size: string;
  material: string;
  surface: Surface;
  finish: string;
  qty: number;
  low: number | null;
  state: "here" | "ordered" | "wishlist";
  /** In use at the desk in front, or on any printer as the server sends it. */
  on: boolean;
  /** How many each printer uses. Missing while it's on means one, on the first. */
  in_use?: Record<string, number>;
  /** How many the desk in front uses, and which others do. The page works them out: see sitAt in lib/desks.ts. */
  used?: number;
  others?: { name: string; count: number }[];
  /** The models the owner says it's for. Missing means printshop works it out: see equipment/fits.ts. */
  for_models?: ModelId[];
  place: string;
  link: string;
  price: number | null;
  note: string;
  /** When a hotend was last put on. A printer with two nozzles takes off the oldest first. */
  on_at?: number;
  /** Where a tool is in the rack, while it's on. */
  position?: number;
  /** A tool for 2.85 mm filament. */
  for_thick?: boolean;
  /** How long a tool has printed, as the printer last said. */
  hours?: number;
  /** The model a hotend or tool fits. Missing means P2S. */
  fits?: ModelId;
  /** The size of bed a plate is for, when it isn't 256 mm. */
  bed?: string;
  /** The model it was taken off by a change of model. */
  was_on?: ModelId;
}

/** How a filament looks. */
export interface Look {
  /** More than one for multicolor filament. */
  hex: string[];
  /** The material as Bambu names it, like "PETG Basic". */
  line: string;
  clear?: boolean;
  /** Two or more colors side by side, not blending into each other. */
  split?: boolean;
  finish?: Finish;
  /** The colors of the flecks in it: shiny ones, dull ones, and a metallic filament's fine ones. */
  glitter?: string[];
  specks?: string[];
  shimmer?: string;
  fiber?: boolean;
}

export type Finish = "regular" | "silk" | "matte" | "metallic" | "glow";

/** What the owner saved about how a filament looks. */
export type SavedLook = Partial<Omit<Look, "line">>;

export type SpoolState = "ordered" | "sealed" | "open" | "finished";

export interface Spool extends Look {
  /** What the owner saved for its filament. */
  look?: SavedLook;
  /** The colors the printer, Bambu or the order gave, where `hex` and `clear` are how it looks. */
  given?: { hex: string[]; clear: boolean };
  id: string;
  brand: string;
  type: string;
  color: string;
  /** Grams of filament left, of a full spool, and of the empty spool itself. */
  left: number;
  total: number;
  tare: number | null;
  state: SpoolState;
  /** It was bought without a spool of its own. Only an unopened one still matters, as `isRefill` says. */
  refill?: boolean;
  place: string;
  price: number | null;
  link: string;
  /** Dates like 2026-12-25, or "". */
  opened: string;
  dried: string;
  note: string;
  /** The AMS slot it's in, or "". With several printers it starts with the printer's name. */
  loaded: string;
  /** The printer it's in, or "". */
  loaded_in: string;
  /** Has a Bambu tag. */
  tagged: boolean;
  in_bambu: boolean;
  /** The running print uses it, also while it waits for its color's next turn. */
  in_print: boolean;
  /** The dates it was finished, and seen to run out until the owner says what became of it. Or "". */
  finished: string;
  empty: string;
}

export interface CatalogColor extends Look {
  name: string;
  sku: string;
  /** Bambu's color code. One starting with T is side by side. */
  code?: string;
}

interface SlotBase {
  id: string;
  n: number;
  label: string;
  /** The library spool that's in it. */
  spool: string | null;
  tagged: boolean;
  /** It's being printed from right now. */
  feeding?: boolean;
}

interface EmptySlot extends SlotBase {
  loaded: false;
  /** There's a spool in it, but it isn't set on the printer. */
  present: boolean;
}

export interface LoadedSlot extends SlotBase, Look {
  loaded: true;
  type: string;
}

export type Slot = EmptySlot | LoadedSlot;

export interface AmsZone {
  /** Numbered as on the printer. */
  slots: number[];
  humidity: number | null;
  temp: number | null;
  drying: number;
}

export interface AmsUnit {
  id: string;
  name: string;
  /** "AMS 2 Pro", "AMS HT" and so on, or "" if it didn't say. */
  model?: string;
  /** It's part of the printer, not an accessory. */
  built_in?: boolean;
  /** Null, like the temperature, when it has no reading or one for each zone. */
  humidity: number | null;
  temp: number | null;
  /** Minutes left, or 0. */
  drying: number;
  /** Only when parts of it have air of their own. */
  zones?: AmsZone[];
  /** Which of two nozzles it feeds, the first tool of a rack, or "" if there's one or the printer didn't say. */
  feeds?: "" | "main" | "auxiliary" | "both" | "tool1";
  slots: Slot[];
}

/** A position in a tool changer's rack, and the tool there. */
export interface Tool {
  /** As on the printer. The slot of the same number feeds it. */
  n: number;
  state: "head" | "rack" | "empty" | "unknown";
  /** On the head with a print running, and no tool change under way. */
  printing: boolean;
  kind: "print" | "cut" | "other" | "";
  size: string;
  made: string;
  flow: "" | "high";
  /** Made for 2.85 mm filament. */
  thick: boolean;
  temp: number | null;
  hours: number | null;
  /** The slot feeding it, or "". */
  from: string;
  /** Filament that reaches it without an AMS. */
  outside: Look | null;
}

export interface Job {
  name: string;
  pct: number;
  mins: number | null;
  paused: boolean;
  preparing: boolean;
  layer: number;
  layers: number;
  /** Which plate of its file this is, from 1. 0 if the printer doesn't say. */
  plate?: number;
}

/** When the status is "off", nothing else is sent. */
export interface Printer {
  status: "off" | "connecting" | "online" | "offline" | (string & {});
  error?: string;
  units?: AmsUnit[];
  job?: Job | null;
  nozzles?: { which: "" | "main" | "auxiliary"; size: string; made: string }[];
  /** Every position of its rack, only on a printer that changes tools. */
  tools?: Tool[];
  /** A printer with two nozzles sends `main` and `auxiliary` instead of `nozzle`. */
  live?: { nozzle?: number; main?: number; auxiliary?: number; bed?: number; chamber?: number; wifi?: number };
}

export interface CareTask {
  id: string;
  name: string;
  must: boolean;
  how: string;
  every: string;
  /** Seconds since 1970, or 0 if it was never logged. */
  last: number;
  from: number;
  /** In `unit`. Null for a job that waits until the printer asks for it. */
  left: number | null;
  unit: "days" | "prints" | "hours" | "asked";
  count?: number;
  /** It was never logged, so `count` is all hours printed. */
  all?: boolean;
  says?: boolean;
  have: string[];
}

export interface Care {
  /** What the printer's screen said and what was printed since, or else `known`. */
  hours: number;
  /** Hours of the prints printshop knows of. Guests don't get it. */
  known?: number;
  /** What the owner typed from the printer's screen, and when. Guests get only when. */
  reading: { hours?: number; at: number } | null;
  prints: number;
  good: number;
  kg: number;
  meters: number;
  month: number;
  longest: { mins: number; name: string } | null;
  since: number | null;
  account: boolean;
  tasks: CareTask[];
  /** Notices the printer is showing. */
  codes: unknown[];
}

/** What the owner chose in the Settings dialog. */
export interface Settings {
  /** Show what each print cost. */
  cost: boolean;
  /** For spools that don't have a price of their own. */
  kg_price: number | null;
  /** A spool with this many grams or less is on the edge. 0 leaves its moods out. */
  edge_g: number;
  /** Guests get no usage figures. */
  hide_usage: boolean;
  /** Look for a new release once a day. Guests aren't told. */
  check_updates?: boolean;
  /** The page may move a project to another group. */
  move_projects: boolean;
}

/** Which version this is. Only the owner is told. See updates.rs. */
export interface Update {
  /** "1.5.0", or "" if it can't be told. */
  version: string;
  /** Exactly that release, and not something made after it. */
  release: boolean;
  /** The newest release, or "" if there's nothing newer. */
  newest: string;
  /** The owner hasn't looked at the newest one yet. */
  notice: boolean;
  /** The last update that was asked for in the page, running or not. */
  progress: UpdateProgress | null;
}

/** What update.sh says about an update. */
export interface UpdateProgress {
  id: string;
  /** "" if it couldn't be told. */
  from: string;
  to: string;
  step: UpdateStep;
  /** Why it ended badly, or "". A newer update.sh may have others. */
  reason: UpdateReason | "" | (string & {});
  at: number;
}
export type UpdateStep =
  | "checking"
  | "downloading"
  | "preparing"
  | "switching"
  | "starting"
  | "going-back"
  /** From here on it's over */
  | "installed"
  | "refused"
  | "failed"
  | "put-back"
  | "stuck";
export type UpdateReason =
  | "not-newest"
  | "withdrawn"
  | "big"
  | "not-a-release"
  | "changed-by-hand"
  | "not-a-successor"
  | "no-projects-folder"
  | "not-allowed"
  | "no-docker"
  | "offline"
  | "download"
  | "build"
  | "switch"
  | "no-start"
  | "cut-off";

/** What /api/updates sends. */
export interface UpdatesView {
  /** When a check was last tried, and when one last worked. Seconds since 1970, or 0. */
  tried: number;
  worked: number;
  /** Everything after the installed version, newest first. */
  releases: Release[];
  /** Whether the newest can be installed from the page, or why not. */
  install: "yes" | "off" | "big" | "not-a-release" | "current" | "running";
  /** Whether it's the Mac app, which is replaced by hand and not with commands. */
  app?: boolean;
  /** What to run to update by hand. */
  commands: string[];
}

export interface Release {
  version: string;
  /** 2027-01-04, or "". */
  date: string;
  /** Markdown, as written on GitHub. */
  notes: string;
  url: string;
  /** Its first number went up, so it needs something from the owner. */
  big: boolean;
}

/** Some grams of one filament, used by a print or taken off by hand. See usage.rs. */
export interface UsageLine {
  split?: boolean;
  /** Seconds since 1970. */
  at: number;
  grams: number;
  /** Empty, like the color, when it isn't known what it was. */
  line: string;
  color: string;
  hex: string[];
  spool: string | null;
  print: string;
  name: string;
  /** The file that was printed, or "". */
  file: string;
  /** The id of the project that file is in, or "". */
  project: string;
  failed: boolean;
  /** Null without a price. Guests don't get it. */
  cost?: number | null;
}

/** A print that a nearly empty spool made it through. */
export interface Win {
  at: number;
  spool: string;
  print: string;
  name: string;
  file: string;
}

export interface Usage {
  since: number | null;
  /** Oldest first, like the wins. */
  lines: UsageLine[];
  wins: Win[];
}

/** A printer that was set up, and everything that's only about that one. */
export interface PrinterDesk {
  id: string;
  /** What the owner calls it. */
  name: string;
  /** The model picked in setup. */
  model: ModelId | "";
  /** What the connected printer really is, when it's saved as another model. Guests don't get it. */
  found?: ModelId;
  printer: Printer;
  /** How its last print went, if that has ended. */
  last: { result: "finished" | "stopped" | "unknown" | null; ended: number } | null;
  care: Care | null;
}

/** What /api/state sends. */
export interface ServerState {
  rev: number;
  low: number;
  settings: Settings;
  site: string;
  /** Whether https://printshop.local is set up, for devices that trust its certificate. */
  local_https: boolean;
  spools: Spool[];
  /** Every saved look, by filament. Guests don't get it. */
  looks?: Record<string, SavedLook>;
  parts: Part[];
  /** In the order they were added. */
  printers: PrinterDesk[];
  cloud: Cloud;
  update?: Update;
}

/** The same, with the things of the printer whose desk is in front. See lib/desks.ts. */
export interface State extends ServerState, Pick<PrinterDesk, "model" | "found" | "printer" | "care"> {
  /** That printer's id, or "" if none is set up. */
  desk: string;
}

/** The sync with Bambu's Filament Manager. */
export interface Cloud {
  status: "off" | "syncing" | "ok" | (string & {});
  error: string;
  last: number;
  count: number | null;
  /** The account's past prints may still come in. */
  reading: boolean;
}

// ── Setup ──

export type ModelId = "P2S" | "P1S" | "A1" | "A1 mini" | "X2D" | "H3C" | "P3C";

/** What the wizard starts from. It never holds the access code or the Bambu token. */
export interface SetupView {
  printers: SetupPrinter[];
  signed_in: boolean;
  /** Only the demo sends this: what to type to see each thing go wrong. */
  hint?: string;
}

export interface SetupPrinter {
  id: string;
  name: string;
  model: ModelId | "";
  /** The AMS picked in setup, or "". */
  ams: string;
  connection: { ip: string; serial: string; has_code: boolean } | null;
}

// ── Projects ──

export type ProjectStatus = "idea" | "active" | "done" | "paused";
export type PrintRating = "" | "good" | "ok" | "failed";

/** One print of a file. Times are in seconds since 1970. */
export interface PrintRun {
  id: string;
  /** The printer it was logged for. */
  printer?: string;
  name: string;
  started: number;
  /** Nothing while it's still printing. */
  ended: number | null;
  /** The same goes for "". */
  result: "finished" | "stopped" | "unknown" | "";
  /** Grams by spool id. */
  used: Record<string, number> | null;
  /** A nearly empty spool made it through. */
  won?: boolean;
}

export interface FileFilament {
  line: string;
  hex: string | null;
  clear?: boolean;
  /** The spool in the library that matches. */
  have: { id?: string; color: string; left: number; loaded: string; ordered?: boolean; hex?: string[] } | null;
}

/** A picture, or a still from a video. `small` means the server has a small copy. */
export interface Shot {
  path: string;
  key: string;
  small: boolean;
}

export interface ProjectFile {
  name: string;
  path: string;
  size: number;
  mtime: number;
  kind: "model" | "picture" | "file";
  ext: string;
  /** Only in iCloud, so the server can't read it. */
  cloud: boolean;
  /** A fingerprint of what's in it. */
  sha: string | null;
  thumb: boolean;
  plates: number;
  meta: { title?: string; designer?: string };
  settings: { layer_height?: string; printer_model?: string };
  filaments: FileFilament[];
  /** Earlier copies, newest first. */
  saves: { sha: string; mtime: number; size: number }[];
  note: string;
  result: PrintRating;
  by: string;
  favorite: boolean;
  /** Chosen by hand to show inside the drawer. */
  drawer: boolean;
  prints: PrintRun[];
  shot?: Shot;
}

/** `was` is "" for something that only says it's different. */
export type Difference = [what: string, was: string, is: string];

/** A model file in a project. */
export interface ModelFile extends ProjectFile {
  /** What sets it apart from the piece's other files. */
  label: string;
  /** Marked by the owner as the one to print. */
  current: boolean;
  /** What differs from the file before it by date, which is called `than`. */
  changes: { than: string; list: Difference[] } | null;
}

/** One thing a project is made of. */
export interface Piece {
  name: string;
  /** The one marked to print, then newest first. */
  files: ModelFile[];
  /** The path of the file that stands for it. */
  front: string;
}

export interface Project {
  /** Its path from 3D Prints, which at the top is the folder's name. */
  id: string;
  /** What hides it besides its own notes: the project it's in, or "moved". Guests aren't told. */
  hidden_by?: string;
  status: ProjectStatus;
  notes: string;
  /** Where the model came from, or "". */
  link: string;
  /** Why project.json can't be read, or "". */
  bad: string;
  secret: boolean;
  favorite: boolean;
  pieces: Piece[];
  /** Everything that isn't a model. */
  files: ProjectFile[];
  removed: { name: string; sha: string }[];
  /** The model that shows inside the drawer. */
  cover: string | null;
  /** The picture on the front of the drawer. */
  photo: Shot | null;
  /** Any picture, when no model has one. */
  picture: string | null;
  mtime: number;
  /** How many model files. */
  count: number;
  printing: boolean;
  /** One of its prints finished on a spool that read empty. */
  won: boolean;
  /** When it was last printed, or 0. */
  printed: number;
}

export interface ProjectList {
  rev: string;
  /** False when the 3D Prints folder isn't connected; nothing else is sent then. */
  on: boolean;
  ready: boolean;
  error: string;
  projects: Project[];
  /** Model files that aren't in a project. */
  loose: ProjectFile[];
  /** Prints that don't match any file. */
  prints: PrintRun[];
  /** How many files are only in iCloud. */
  cloud: number;
  /** Folders with models that are too deep to be read. Guests don't get them. */
  deep: string[];
}

export interface Guest {
  id: string;
  name: string;
  /** When they last signed in. Nothing if they haven't yet. */
  seen: number | null;
}
