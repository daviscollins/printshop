import { expect, test, vi } from "vitest";
import type { UpdateProgress } from "../types";
import { commandLine, isLongAway, isRunning, latest, nameOf, standing, stepAt, whatWentWrong } from "./updates";

const NOW = Date.now() / 1000;
const update = { version: "1.5.0", release: true, newest: "", notice: false, progress: null };

test("only a check that worked makes it up to date", () => {
  expect(standing(update, { tried: NOW, worked: NOW })).toMatch(/^Up to date\. Checked /);
  expect(standing(update, { tried: NOW, worked: NOW - 60 })).toMatch(/^The last check didn't work\. Checked /);
  expect(standing(update, { tried: NOW, worked: 0 })).toBe("The last check didn't work. Not checked yet.");
  expect(standing(update, { tried: 0, worked: 0 })).toBe("Not checked yet.");
});

test("a newer release, and copies that aren't on one", () => {
  const checked = { tried: NOW, worked: NOW };
  expect(standing({ ...update, newest: "1.6.0" }, checked)).toBe("1.6.0 is available.");
  expect(standing({ ...update, release: false }, checked)).toMatch(/^Has unreleased changes\. Checked /);
  expect(standing({ ...update, version: "", release: false }, checked)).toMatch(/^Version unknown\. Checked /);
  expect([nameOf(update), nameOf({ ...update, version: "" })]).toEqual(["printshop 1.5.0", "printshop"]);
});

test("the commands stop at the first that fails", () => {
  expect(commandLine(["cd '/a b'", "git pull", "./setup.sh"])).toBe("cd '/a b' && git pull && ./setup.sh");
});

const progress: UpdateProgress = { id: "3f9a01bc", from: "1.5.0", to: "1.6.0", step: "preparing", reason: "", at: NOW };

test("follows the steps, also while nothing answers", () => {
  expect([stepAt(progress, false), stepAt({ ...progress, step: "starting" }, false), stepAt(progress, true)]).toEqual([
    2, 3, 3,
  ]);
  expect([isRunning(progress), isRunning({ ...progress, step: "installed" }), isRunning(null)]).toEqual([
    true,
    false,
    false,
  ]);
});

test("says what went wrong, and which version there is now", () => {
  expect(whatWentWrong({ ...progress, step: "refused", reason: "offline" })).toMatch(
    /^GitHub .* You still have 1\.5\.0, and nothing/,
  );
  expect(whatWentWrong({ ...progress, step: "put-back", reason: "no-start" })).toMatch(
    /didn't start\. printshop went back to 1\.5\.0/,
  );
  expect(whatWentWrong({ ...progress, step: "stuck", reason: "no-start" })).toMatch(/setup\.sh/);
  expect(whatWentWrong({ ...progress, step: "stuck", reason: "no-start" }, true)).not.toMatch(/setup\.sh/);
  expect(whatWentWrong({ ...progress, step: "failed", reason: "from-the-future", from: "" })).toBe(
    "Something went wrong. You still have the version you had, and nothing changed.",
  );
  expect([whatWentWrong(progress), whatWentWrong({ ...progress, step: "installed" }), whatWentWrong(null)]).toEqual([
    "",
    "",
    "",
  ]);
  const waiting = { ...update, newest: "1.6.0" };
  expect(standing({ ...waiting, progress })).toBe("1.6.0 is being installed.");
  const failed: UpdateProgress = { ...progress, step: "failed", reason: "build" };
  expect(standing({ ...waiting, progress: failed })).toBe("1.6.0 is available. The last try didn't work.");
  expect(standing({ ...waiting, newest: "1.7.0", progress: failed })).toBe("1.7.0 is available.");
});

test("looks it up again when the last try found another release", async () => {
  const asked: string[] = [];
  vi.stubGlobal("fetch", async (path: string) => {
    asked.push(path);
    return Response.json({});
  });
  await latest(null);
  await latest({ ...progress, step: "failed", reason: "build" });
  await latest({ ...progress, step: "refused", reason: "not-newest" });
  vi.unstubAllGlobals();
  expect(asked).toEqual(["/api/updates", "/api/updates", "/api/updates/check"]);
});

test("away is long after 5 minutes", () => {
  expect([isLongAway(0, 299_000), isLongAway(0, 300_000)]).toEqual([false, true]);
});
