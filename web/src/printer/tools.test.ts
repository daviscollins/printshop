import { expect, test } from "vitest";
import type { Tool } from "../types";
import { toolDetails, toolPrinting, toolSize } from "./tools";

const tool = (n: number, changes: Partial<Tool> = {}): Tool => ({
  n,
  state: "rack",
  printing: false,
  kind: "print",
  size: "0.4",
  made: "hardened steel",
  flow: "",
  thick: false,
  temp: 40,
  hours: 1,
  from: "",
  outside: null,
  ...changes,
});

test("the label names the tool that prints and its own temperature", () => {
  const head = tool(3, { state: "head", printing: true, temp: 219.6 });
  expect(toolPrinting([tool(1), tool(2), head])).toBe("Tool 3, 220 °C");
  expect(toolPrinting([tool(1), { ...head, temp: null }])).toBe("Tool 3");
});

test("it names none during a tool change, or with a tool on the head and no print", () => {
  expect(toolPrinting([tool(1), tool(2)])).toBe("");
  expect(toolPrinting([tool(1), tool(3, { state: "head" })])).toBe("");
});

test("each position says what's there", () => {
  expect(toolSize(tool(1))).toBe("0.4 mm");
  expect(toolSize(tool(1, { state: "empty", size: "" }))).toBe("Empty");
  expect(toolSize(tool(1, { state: "unknown", kind: "", size: "" }))).toBe("Not reported");
  expect(toolSize(tool(1, { kind: "cut", size: "" }))).toBe("Cutting tool");
  expect(toolSize(tool(1, { kind: "other", size: "" }))).toBe("Not a print tool");
  expect(toolDetails(tool(1, { flow: "high" }))).toBe("hardened steel, high flow");
  expect(toolDetails(tool(8, { made: "", thick: true }))).toBe("for 2.85 mm filament");
});
