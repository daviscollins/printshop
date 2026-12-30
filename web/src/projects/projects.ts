// Finding projects and files, and describing them.
import { fileUrl } from "../lib/api";
import { day, grams, listed, minutes, plural, stem, when } from "../lib/format";
import { spoolName } from "../filament/spools";
import { shop } from "../store.svelte";
import type { PrintRating, PrintRun, ModelFile, Piece, Project, ProjectFile, ProjectStatus, Shot } from "../types";
import { canShow3d } from "../viewer/gpu";
import { isDrawable } from "../viewer/models";
import { costOf, money } from "./cost";

export const STATUSES: Record<ProjectStatus, string> = {
  idea: "Idea",
  active: "In progress",
  done: "Finished",
  paused: "On hold",
};
export const RATINGS: Record<PrintRating, string> = { "": "Not rated", good: "Good", ok: "OK", failed: "Failed" };

export const findProject = (id: string) => shop.projects?.projects?.find(p => p.id === id);
export const modelsOf = (p: Project) => p.pieces.flatMap(piece => piece.files);
/** A project's own name, with its group when another project is called the same. */
export const projectName = (p: Project) =>
  p.group && shop.projects?.projects?.some(o => o !== p && o.name === p.name) ? `${p.name} (${p.group})` : p.name;
/** "4 pieces", or "2 files" when they're all of one piece. */
export const contentsOf = (p: Project) =>
  p.pieces.length > 1 ? plural(p.pieces.length, "piece") : plural(p.count, "file");
export const isVideo = (name: string) => /\.(mov|mp4|m4v|webm)$/i.test(name);

/** The small copy of a picture, or the picture itself while there isn't one. */
export const shotUrl = (shot: Shot) => (shot.small ? "/photo/" + shot.key : fileUrl(shot.path));

/** What a model calls itself, or its file name. */
export const modelName = (f: ProjectFile) => f.meta.title || stem(f.name);
/** What a file is called in its piece. The only one has the name of the piece. */
export const fileName = (f: ModelFile, piece: Piece) => (piece.files.length > 1 ? f.label : piece.name);

/** The same, with the piece it's in, for where that can't be seen. */
export const fullName = (f: ModelFile, piece: Piece) => {
  const name = fileName(f, piece);
  return name === piece.name ? name : listed(piece.name, name);
};

export const isPrinting = (f: ProjectFile) => f.prints.some(p => !p.ended);

/** The project and file that the printer at the desk in front is printing right now, if they're known. */
export function printing(): { project: Project; file: ModelFile } | undefined {
  const { desk, printers } = shop.data ?? {};
  // One that doesn't say which printer it's on is from before there could be several
  const isOurs = ({ printer }: PrintRun) => (printer || printers?.[0]?.id) === desk;
  for (const project of shop.projects?.projects ?? []) {
    const file = modelsOf(project).find(f => f.prints.some(p => !p.ended && isOurs(p)));
    if (file) return { project, file };
  }
}

/** The same, if it can be shown on the desk in 3D. */
export function livePrint() {
  const { status, job } = shop.data?.printer ?? {};
  const file = printing()?.file;
  return status === "online" && job && file && canShow3d() && isDrawable(file) && file.size <= 16e6 ? file : undefined;
}

export function describePrint(run: PrintRun) {
  const took = run.ended ? (run.ended - run.started) / 60 : 0;
  const ending = { finished: "finished", stopped: "stopped early", unknown: "ending unknown" }[run.result ?? "unknown"];
  const used = Object.entries(run.used ?? {}).map(([id, amount]) => {
    const spool = shop.data?.spools.find(s => s.id === id);
    return `about ${grams(amount)}${spool ? " of " + spoolName(spool) : ""}`;
  });
  const cost = shop.data ? costOf(run, shop.data.spools, shop.data.settings) : null;
  return listed(
    when(run.started),
    run.ended ? ending + (took > 1 && run.result !== "unknown" ? " after " + minutes(took) : "") : "printing now",
    ...used,
    cost !== null && money(cost),
  );
}

/** "Printed 3 times, last Dec 24", or "" if it never finished. */
export function printHistory(f: ProjectFile) {
  const ends = f.prints.filter(p => p.result === "finished").map(p => p.ended ?? 0);
  if (!ends.length) return "";
  return (ends.length > 1 ? `Printed ${ends.length} times, last ` : "Printed ") + day(Math.max(...ends));
}
