import { expect, test } from "vitest";
import type { Project } from "../types";
import { fileChoices, matching, MOST, projectChoices } from "./choose";

const project = (id: string, files: [name: string, mtime: number][] = []) =>
  ({ id, pieces: [{ files: files.map(([name, mtime]) => ({ name, path: `${id}/${name}`, mtime })) }] }) as Project;
const names = (choices: { id: string }[]) => choices.map(c => c.id);

test("projects by part of their name or place", () => {
  const choices = projectChoices(["Lamp", "Gifts/Leo/Tag", "Gifts/Mia/Tag", "Clamp"].map(id => project(id)));
  expect(choices[1]).toEqual({ id: "Gifts/Leo/Tag", name: "Tag", about: "Gifts, Leo" });
  expect(names(matching(choices, "tag mia"))).toEqual(["Gifts/Mia/Tag"]);
  expect(names(matching(choices, "GIFTS"))).toEqual(["Gifts/Leo/Tag", "Gifts/Mia/Tag"]);
  expect(names(matching(choices, "lamp"))).toEqual(["Lamp", "Clamp"]);
  expect(names(matching([...choices].reverse(), "lamp"))).toEqual(["Lamp", "Clamp"]);
  expect(matching(choices, "nothing")).toEqual([]);
});

test("before anything is typed the first few are offered", () => {
  const many = projectChoices(Array.from({ length: 30 }, (_, i) => project(`p${i}`)));
  expect(names(matching(many, " "))).toEqual(names(many.slice(0, MOST)));
});

test("a print's likeliest files: shared words, then the last one saved before it", () => {
  const projects = [
    project("Chess", [
      ["rook_tall.3mf", 10],
      ["pawn.3mf", 50],
    ]),
    project("Gifts/Box", [
      ["lid.3mf", 90],
      ["base.3mf", 200],
    ]),
  ];
  const choices = fileChoices(projects, { name: "rook_final_plate_2", started: 100 });
  expect(choices.map(c => c.name)).toEqual(["rook_tall", "lid", "pawn", "base"]);
  expect(choices[1].about).toBe("Box, Gifts");
});
