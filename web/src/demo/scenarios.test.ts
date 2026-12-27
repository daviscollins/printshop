import { expect, test } from "vitest";
import { moodOf, readsEmpty } from "../filament/moods";
import type { Spool } from "../types";
import { playScene, sceneInUrl, SCENES, type Scene } from "./scenarios";

const was = { id: "orange", left: 640, state: "open", empty: "", finished: "", in_print: false } as Spool;
const slots = { its: "0-1", other: "0-3" };

test("each scene shows its moment, whatever was shown before", () => {
  const spool = { ...was };
  const seen = (["super", "scared", "empty", "wobble", "standard"] as Scene[]).map(scene => {
    const feeding = playScene(scene, spool, was, slots);
    const shown = { ...spool, in_print: feeding === slots.its };
    const result = readsEmpty(shown) ? "asked" : moodOf(shown, 30);
    spool.state = "finished"; // the visitor did something
    spool.finished = "2026-12-27";
    return result;
  });
  expect(seen).toEqual(["super", "scared", "asked", "shaky", ""]);
  playScene("standard", spool, was, slots);
  expect(spool).toEqual(was);
});

test("a scene can be linked to", () => {
  expect(Object.keys(SCENES).map(name => sceneInUrl("?scene=" + name))).toEqual(Object.keys(SCENES));
  expect([sceneInUrl(""), sceneInUrl("?scene=nope"), sceneInUrl("?scene=toString")]).toEqual([null, null, null]);
});
