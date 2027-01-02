import { expect, test } from "vitest";
import { heardOfHelper, helperLink, installCommand } from "./helper";

test("the helper says when it's installed and when it's gone", () => {
  expect(heardOfHelper("#helper=on")).toBe(true);
  expect(heardOfHelper("#helper=off")).toBe(false);
  expect(heardOfHelper("")).toBeNull();
  expect(heardOfHelper("#helper=maybe")).toBeNull();
});

test("a link carries the file's path whatever is in it", () => {
  const link = new URL(helperLink("Toys/Frog & #1/a?.3mf"));
  expect(link.host).toBe("open");
  expect(link.searchParams.get("path")).toBe("Toys/Frog & #1/a?.3mf");
});

test("the command ends with where printshop is", () => {
  expect(installCommand("http://printshop.local")).toMatch(/ \| bash -s -- http:\/\/printshop\.local$/);
});
