import { expect, test } from "vitest";
import type { Project } from "../types";
import { addresses, groupsOf, itemsIn, nameOf, placeOf, wayTo } from "./groups";

const project = (id: string) => ({ id }) as Project;
const shown = (ids: string[], group?: string) =>
  itemsIn(ids.map(project), group).map(({ id, group }) => (group ? `${id} (${group.projects.length})` : id));

test("names and places", () => {
  expect([nameOf("Lamp"), placeOf("Lamp")]).toEqual(["Lamp", ""]);
  expect([nameOf("Gifts/For Leo/Hilda"), placeOf("Gifts/For Leo/Hilda")]).toEqual(["Hilda", "Gifts, For Leo"]);
  expect(wayTo("Gifts/For Leo/Hilda")).toEqual(["Gifts", "Gifts/For Leo"]);
});

test("a group stands where its first project would, and counts all that's in it", () => {
  const ids = ["Lamp", "Gifts/For Leo/Hilda", "Box", "Gifts/Tag", "Games/Rook"];
  expect(shown(ids)).toEqual(["Lamp", "Gifts (2)", "Box", "Games (1)"]);
  expect(shown(ids, "Gifts")).toEqual(["Gifts/For Leo (1)", "Gifts/Tag"]);
  expect(shown(ids, "Gifts/For Leo")).toEqual(["Gifts/For Leo/Hilda"]);
  expect(shown(ids, "Gift")).toEqual([]);
  expect(groupsOf(ids)).toEqual(["Games", "Gifts", "Gifts/For Leo"]);
});

test("without groups nothing is different", () => {
  expect(shown(["b", "a", "c"])).toEqual(["b", "a", "c"]);
  expect(groupsOf(["b", "a"])).toEqual([]);
});

test("a project inside another one stands beside it", () => {
  const ids = ["Gifts/Box", "Gifts/Box/extras/Lid", "Lamp/Shade", "Lamp"];
  expect(shown(ids)).toEqual(["Gifts (2)", "Lamp/Shade", "Lamp"]);
  expect(shown(ids, "Gifts")).toEqual(["Gifts/Box", "Gifts/Box/extras/Lid"]);
  expect(groupsOf(ids)).toEqual(["Gifts"]);
});

test("everything has an address of its own", () => {
  const found = addresses(["Gifts/Hilda", "Gifts Hilda", "Gifts-Hilda", "floppy eggs", "Gifts/a b", "Gifts/a-b"]);
  expect(found.get("floppy eggs")).toBe("floppy-eggs");
  expect(found.get("Gifts")).toBe("Gifts");
  expect(found.get("Gifts/Hilda")).toBe("Gifts/Hilda");
  expect([found.get("Gifts Hilda"), found.get("Gifts-Hilda")]).toEqual(["Gifts-Hilda", "Gifts-Hilda~2"]);
  expect([found.get("Gifts/a b"), found.get("Gifts/a-b")]).toEqual(["Gifts/a-b", "Gifts/a-b~2"]);
  expect(new Set(found.values()).size).toBe(found.size);
});
