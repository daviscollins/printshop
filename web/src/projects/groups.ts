// Projects are known by their path in 3D Prints, such as "Gifts/For Leo/door sign". The folders on the way to one are
// groups. The server says nothing about those: they're made here, out of the projects that this visitor was sent.
import { slug } from "../lib/format";
import type { Project } from "../types";

/** What a project or group is called. */
export const nameOf = (id: string) => id.slice(id.lastIndexOf("/") + 1);
/** The path of the folder it's in, or "" at the top. */
export const parentOf = (id: string) => id.slice(0, Math.max(0, id.lastIndexOf("/")));
/** A path in words: "Gifts, For Leo". */
export const inWords = (path: string) => path.split("/").join(", ");
/** The groups it's in, in words, or "" at the top. */
export const placeOf = (id: string) => inWords(parentOf(id));

/** Every folder on the way to something, from the top down. */
export const wayTo = (id: string) => [...id.matchAll(/\//g)].map(slash => id.slice(0, slash.index));

/** The group that shows it. A project inside another project stands beside that one. */
function homeOf(id: string, projects: Set<string>) {
  const outer = wayTo(id).find(folder => projects.has(folder));
  return parentOf(outer ?? id);
}

/** The paths of all groups, in alphabetical order. */
export function groupsOf(ids: string[]) {
  const projects = new Set(ids);
  const groups = new Set(ids.flatMap(id => wayTo(homeOf(id, projects) + "/")).filter(Boolean));
  return [...groups].sort((a, b) => a.localeCompare(b));
}

export interface Group {
  id: string;
  /** All projects in it, at any depth. */
  projects: Project[];
}
/** What a drawer on a cart is for. */
export type Item =
  { id: string; project: Project; group?: undefined } | { id: string; group: Group; project?: undefined };

/** What's directly in a group, or at the top for "". A group comes where the first of its projects would. */
export function itemsIn(projects: Project[], group = ""): Item[] {
  const ids = new Set(projects.map(p => p.id));
  const start = group && group + "/";
  const items = new Map<string, Item>();
  for (const project of projects) {
    const home = homeOf(project.id, ids);
    if (home === group) items.set(project.id, { id: project.id, project });
    else if (home.startsWith(start)) {
      const id = start + home.slice(start.length).split("/")[0];
      const there = items.get(id)?.group;
      if (there) there.projects.push(project);
      else items.set(id, { id, group: { id, projects: [project] } });
    }
  }
  return [...items.values()];
}

export const itemOf = (project: Project): Item => ({ id: project.id, project });

/**
 * What each project and group is called in an address: {its path: "Gifts/For-Leo/door-sign"}. Two side by side that
 * would be called the same get a number.
 */
export function addresses(ids: string[]) {
  const found = new Map([["", ""]]);
  const taken = new Set<string>();
  const all = new Set(ids.flatMap(id => [...wayTo(id), id]));
  // A folder comes before what's in it
  for (const id of [...all].sort()) {
    const parent = found.get(parentOf(id));
    const plain = (parent && parent + "/") + slug(nameOf(id));
    let address = plain;
    for (let n = 2; taken.has(address); n++) address = `${plain}~${n}`;
    taken.add(address);
    found.set(id, address);
  }
  found.delete("");
  return found;
}
