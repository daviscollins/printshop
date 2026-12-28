// Which desk a device shows: the realistic one, or a plain card with the same information
export type Look = "minimal" | "standard";

/** What was chosen here, or what suits the printer: a rack of tools and an AMS to match crowd the realistic desk. */
export const deskFor = (chosen: Look | null, tools: number): Look => chosen ?? (tools ? "minimal" : "standard");

/** Whether to explain, once, why the desk is minimal: only to an owner who didn't choose it. */
export const explains = (chosen: Look | null, tools: number, seen: boolean, guest: boolean) =>
  !chosen && tools > 0 && !seen && !guest;
