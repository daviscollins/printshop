import { expect, test, vi } from "vitest";
import type { Project, ProjectFile, Version } from "../types";
import { favoritesOf, inOrder, matchesProject, statusFilters } from "./search";

// It reads the address bar as it loads, and there is none here
vi.mock("../store.svelte", () => ({ shop: {} }));

const file = (f: Partial<Version>) =>
  ({ name: "lid.3mf", path: "Box/lid.3mf", note: "", label: "", meta: {}, filaments: [], prints: [], ...f }) as Version;
const project = (p: Partial<Project>) =>
  ({ id: "Box", status: "active", notes: "", parts: [], printing: false, mtime: 0, count: 1, ...p }) as Project;

test("what's printing comes first, then what's in progress, then the latest", () => {
  const projects = [
    project({ id: "old", status: "done", mtime: 1 }),
    project({ id: "new", status: "done", mtime: 9 }),
    project({ id: "active", mtime: 2 }),
    project({ id: "printing", status: "idea", printing: true }),
  ];
  expect(inOrder(projects).map(p => p.id)).toEqual(["printing", "active", "new", "old"]);
});

test("there are no filters while every project has the same status", () => {
  expect(statusFilters([project({}), project({})])).toEqual([]);
  expect(statusFilters([project({}), project({ status: "done" })]).map(f => f.id)).toEqual(["all", "active", "done"]);
});

test("a project is found by its files", () => {
  const p = project({ parts: [{ name: "lid", versions: [file({ note: "Too loose" })] }] });
  expect(matchesProject(p, ["box", "loose"])).toBe(true);
  expect(matchesProject(p, ["hinge"])).toBe(false);
});

test("projects, versions and loose files can be favorites", () => {
  const versions = [file({ label: "v2", favorite: true }), file({ label: "v1" })];
  const loose = [file({ name: "hook.stl", path: "hook.stl", mtime: 0, favorite: true }) as ProjectFile];
  const list = { projects: [project({ favorite: true, parts: [{ name: "lid", versions }] })], loose };
  expect(favoritesOf(list as never, []).map(f => f.name)).toEqual(["Box", "lid, v2", "hook"]);
  expect(favoritesOf(list as never, ["hook"]).map(f => f.path)).toEqual(["hook.stl"]);
});
