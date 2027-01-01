// What the Projects tab shows, and in what order.
import { day, listed } from "../lib/format";
import type { Project, ProjectFile, ProjectList, ProjectStatus, Shot } from "../types";
import { nameOf, placeOf } from "./groups";
import { contentsOf, fullName, modelName, modelsOf, printHistory, STATUSES } from "./projects";

export type StatusFilter = "all" | ProjectStatus;

const has = (text: string, words: string[]) => words.every(w => text.toLowerCase().includes(w));

/** What's printing first, then what's in progress, then the latest. */
export const inOrder = (projects: Project[]) =>
  [...projects].sort(
    (a, b) =>
      Number(b.printing) - Number(a.printing) ||
      Number(b.status === "active") - Number(a.status === "active") ||
      b.mtime - a.mtime,
  );

/** The filter buttons, or none when all projects have the same status. */
export function statusFilters(projects: Project[]): { id: StatusFilter; label: string }[] {
  const used = (Object.keys(STATUSES) as ProjectStatus[])
    .map(id => ({ id, count: projects.filter(p => p.status === id).length }))
    .filter(s => s.count);
  return used.length > 1
    ? [{ id: "all", label: "All" }, ...used.map(s => ({ id: s.id, label: `${STATUSES[s.id]} (${s.count})` }))]
    : [];
}

export function matchesProject(p: Project, words: string[]) {
  const files = modelsOf(p).flatMap(f => [
    f.name,
    f.note,
    f.meta.title,
    f.meta.designer,
    ...f.filaments.map(x => x.line),
  ]);
  return has([p.id, p.notes, STATUSES[p.status], ...p.pieces.map(piece => piece.name), ...files].join(" "), words);
}

/** A project, a file in one, or a file on its own. */
export interface Favorite {
  project?: string;
  path?: string;
  name: string;
  detail: string;
  picture?: Pick<ProjectFile, "thumb" | "sha" | "cloud">;
  photo?: Shot | null;
}

export function favoritesOf({ projects, loose }: ProjectList, words: string[]): Favorite[] {
  const found: { favorite: Favorite; text: string }[] = [];
  for (const p of projects) {
    if (p.favorite) {
      found.push({
        text: p.id + p.notes,
        favorite: {
          project: p.id,
          name: nameOf(p.id),
          detail: [placeOf(p.id), p.printed ? "Last printed " + day(p.printed) : contentsOf(p)]
            .filter(Boolean)
            .join(". "),
          picture: { thumb: !!p.cover, sha: p.cover, cloud: false },
          photo: p.photo,
        },
      });
    }
    for (const piece of p.pieces)
      for (const f of piece.files) {
        if (!f.favorite) continue;
        found.push({
          text: p.id + f.name + f.note,
          favorite: {
            project: p.id,
            path: f.path,
            name: fullName(f, piece),
            detail: [listed(nameOf(p.id), placeOf(p.id)), printHistory(f)].filter(Boolean).join(". "),
            picture: f,
          },
        });
      }
  }
  for (const f of loose) {
    if (!f.favorite) continue;
    found.push({
      text: f.name,
      favorite: {
        path: f.path,
        name: modelName(f),
        detail: printHistory(f) || (f.meta.designer ? "by " + f.meta.designer : day(f.mtime)),
        picture: f,
      },
    });
  }
  return found.filter(({ favorite: f, text }) => has(f.name + f.detail + text, words)).map(f => f.favorite);
}
