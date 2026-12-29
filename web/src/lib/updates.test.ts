import { expect, test } from "vitest";
import { commandLine, nameOf, standing } from "./updates";

const NOW = Date.now() / 1000;
const update = { version: "1.5.0", release: true, newest: "", notice: false };

test("only a check that worked makes it up to date", () => {
  expect(standing(update, { tried: NOW, worked: NOW })).toMatch(/^Up to date\. Checked /);
  expect(standing(update, { tried: NOW, worked: NOW - 60 })).toMatch(/^The last check didn't work\. Checked /);
  expect(standing(update, { tried: NOW, worked: 0 })).toBe("The last check didn't work. Not checked yet.");
  expect(standing(update, { tried: 0, worked: 0 })).toBe("Not checked yet.");
});

test("a newer release, and copies that aren't on one", () => {
  const checked = { tried: NOW, worked: NOW };
  expect(standing({ ...update, newest: "1.6.0" }, checked)).toMatch(/^Installed\. Checked /);
  expect(standing({ ...update, release: false }, checked)).toMatch(/^Made after that release\. /);
  expect(standing({ ...update, version: "", release: false }, checked)).toMatch(/^Not made from a release\. /);
  expect([nameOf(update), nameOf({ ...update, version: "" })]).toEqual(["printshop 1.5.0", "printshop"]);
});

test("the commands stop at the first that fails", () => {
  expect(commandLine(["cd '/a b'", "git pull", "./setup.sh"])).toBe("cd '/a b' && git pull && ./setup.sh");
});
