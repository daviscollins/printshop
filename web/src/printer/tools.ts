// The tools of a printer that changes them, in words
import { listed } from "../lib/format";
import type { Tool } from "../types";

/** What's at a position: a tool's nozzle size, or why there's none. */
export function toolSize({ state, kind, size }: Tool): string {
  if (state === "empty") return "Empty";
  if (state === "unknown") return "Not reported";
  if (kind === "cut") return "Cutting tool";
  if (kind === "other") return "Not a print tool";
  return size ? size + " mm" : "Size not reported";
}

/** The same in as few words as fit beside a slot. */
export function toolShort(tool: Tool): string {
  if (tool.state === "empty") return "No tool";
  if (tool.kind === "cut") return "Cutter";
  return tool.size ? tool.size + " mm" : "";
}

/** The rest of what's known about it: "hardened steel, high flow". */
export const toolDetails = ({ made, flow, thick }: Tool) =>
  listed(made, flow === "high" && "high flow", thick && "for 2.85 mm filament");

/** "Tool 3, 220 °C", or nothing while no tool is printing, as during a tool change. */
export function toolPrinting(tools: Tool[]): string {
  const tool = tools.find(t => t.printing);
  return tool ? listed(`Tool ${tool.n}`, tool.temp != null && `${Math.round(tool.temp)} °C`) : "";
}
