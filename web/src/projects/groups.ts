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

/** Folders that hold what a project is made of, as the server has them in folder.rs. */
const PARTS = ["3mf", "files", "images", "photos", "pictures", "renders", "step", "stl", "stls"];

/** One of the projects that a project would become. */
export interface Part {
  name: string;
  /** Its models, by their names inside the project. */
  files: string[];
  /** The path of the one that stands for it. */
  front: string;
}

/**
 * What a project would become as a group: a project for each folder in it that has models, and one for each piece of
 * the rest. The one with the project's own name comes first, as it gets the pictures and other files.
 */
export function partsOf(project: Project): Part[] {
  const start = project.id.length + 1;
  const folders = new Map<string, Part>();
  const pieces: Part[] = [];
  for (const piece of project.pieces) {
    const loose: string[] = [];
    for (const { path } of piece.files) {
      const name = path.slice(start);
      const folder = name.slice(0, Math.max(0, name.indexOf("/")));
      if (!folder || PARTS.includes(folder.toLowerCase())) loose.push(name);
      else if (folders.has(folder)) folders.get(folder)!.files.push(name);
      else folders.set(folder, { name: folder, files: [name], front: path });
    }
    if (loose.length) pieces.push({ name: piece.name, files: loose, front: `${project.id}/${loose[0]}` });
  }
  // A new folder can't take a name that's there, or one that a folder inside a project has
  const taken = new Set([...folders.keys(), ...PARTS].map(name => name.toLowerCase()));
  for (const { path } of project.files) {
    const name = path.slice(start);
    taken.add(name.split("/")[0].toLowerCase());
  }
  for (const piece of pieces) {
    for (const file of piece.files) taken.add(file.split("/")[0].toLowerCase());
    const plain = piece.name.replace(/[/\\:]/g, "-").replace(/^[. ]+/, "") || "Project";
    let name = plain;
    for (let n = 2; taken.has(name.toLowerCase()); n++) name = `${plain} ${n}`;
    taken.add(name.toLowerCase());
    piece.name = name;
  }
  const own = nameOf(project.id).toLowerCase();
  return [...folders.values(), ...pieces].sort(
    (a, b) => Number(b.name.toLowerCase() === own) - Number(a.name.toLowerCase() === own),
  );
}
