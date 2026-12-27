import { expect, test } from "vitest";
import { fromOldLink, linkedProject, projectUrl, tabUrl } from "./address";

test("projects have readable addresses that lead back to them", () => {
  expect(projectUrl("floppy eggs")).toBe("/projects/floppy-eggs");
  expect(linkedProject("/projects/floppy-eggs")).toBe("floppy-eggs");
  expect(linkedProject("/projects/floppy%20eggs")).toBe("floppy-eggs");
  expect(linkedProject(projectUrl("50% bigger?"))).toBe("50%-bigger?");
  expect(["/projects", "/projects/", "/equipment", "/projects/%"].map(linkedProject)).toEqual(["", "", "", ""]);
});

test("a tab's own address", () => {
  expect(["/", "/usage", "/equipment", "/projects/floppy-eggs"].map(tabUrl)).toEqual([
    "/",
    "/",
    "/equipment",
    "/projects",
  ]);
});

test("links with a # still work", () => {
  expect(["#projects", "#accessories", "#projects/floppy%20eggs", "#guest=x", ""].map(fromOldLink)).toEqual([
    "/projects",
    "/equipment",
    "/projects/floppy-eggs",
    "",
    "",
  ]);
});
