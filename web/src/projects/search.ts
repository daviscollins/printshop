// What the Projects tab shows, and in what order.
import { day, listed, plural } from "../lib/format";
import type { Project, ProjectFile, ProjectList, ProjectStatus, Shot } from "../types";
import { modelName, printHistory, STATUSES, versionName } from "./projects";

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
  const files = p.parts
    .flatMap(part => part.versions)
    .flatMap(f => [f.name, f.note, f.meta.title, f.meta.designer, ...f.filaments.map(x => x.line)]);
  return has([p.id, p.notes, STATUSES[p.status], ...p.parts.map(part => part.name), ...files].join(" "), words);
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
          name: p.id,
          detail: p.printed ? "Last printed " + day(p.printed) : plural(p.count, "file"),
          picture: { thumb: !!p.cover, sha: p.cover, cloud: false },
          photo: p.photo,
        },
      });
    }
    for (const part of p.parts)
      for (const f of part.versions) {
        if (!f.favorite) continue;
        const version = versionName(f, part);
        const alone = part.versions.length < 2 || version === part.name;
        found.push({
          text: p.id + f.name + f.note,
          favorite: {
            project: p.id,
            path: f.path,
            name: alone ? part.name : listed(part.name, version),
            detail: [p.id, printHistory(f)].filter(Boolean).join(". "),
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
