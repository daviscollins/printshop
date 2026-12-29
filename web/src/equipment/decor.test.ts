import { expect, test } from "vitest";
import { DECOR, decorOf } from "./decor";

test("the first desk has the plant, and the second has Ari on the wall instead", () => {
  expect([decorOf(0), decorOf(1)]).toEqual([{ ornament: "plant" }, { picture: "ari" }]);
  expect(decorOf(-1)).toEqual(decorOf(0)); // no printer yet
});

test("no two desks look the same, until there are a lot of them", () => {
  expect(new Set(DECOR.map(d => `${d.picture} ${d.ornament}`)).size).toBe(14);
  expect(decorOf(14)).toEqual(decorOf(0));
});
