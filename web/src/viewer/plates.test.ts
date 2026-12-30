import { expect, test } from "vitest";
import type { Job } from "../types";
import { plateOf } from "./plates";

const job = (name: string, plate?: number) => ({ name, plate }) as Job;
const plates = (...names: string[]) => names.map((name, i) => ({ number: i + 1, name }));

test("the printer's number says which plate it is, also when an empty one was left out", () => {
  expect(plateOf(job("box_Lid", 2), plates("Box", "Lid"))).toBe(1);
  expect(
    plateOf(job("box", 3), [
      { number: 1, name: "" },
      { number: 3, name: "" },
    ]),
  ).toBe(1);
  expect(plateOf(job("petals_6 petals", 3), plates("6 petals", "6 petals", "6 petals"))).toBe(2);
});

test("without a number it goes by the print's name", () => {
  expect(plateOf(job("box_plate_2"), plates("", ""))).toBe(1);
  expect(plateOf(job("box_v2_Lid", 0), plates("Box", "Lid"))).toBe(1);
  expect(plateOf(job("box_Big_Lid"), plates("Lid", "Big_Lid"))).toBe(1);
});

test("it's the first one when nothing says which", () => {
  expect(plateOf(null, plates("Box", "Lid"))).toBe(0);
  expect(plateOf(job("box"), plates("Box", "Lid"))).toBe(0);
  expect(plateOf(job("box", 7), plates("Box", "Lid"))).toBe(0);
  expect(plateOf(job("petals_6 petals"), plates("4 petals", "6 petals", "6 petals"))).toBe(0);
  expect(plateOf(job("box", 2), plates(""))).toBe(0);
});
