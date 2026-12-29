// What the page says about versions and updates.
import type { Update, UpdatesView } from "../types";
import { when } from "./format";

export const nameOf = ({ version }: Update) => (version ? `printshop ${version}` : "printshop");

/** One line about where things stand, for Settings. Never says "up to date" on the strength of a check that failed. */
export function standing({ version, release, newest }: Update, view?: Pick<UpdatesView, "tried" | "worked">) {
  if (!view) return " "; // on its way
  const { tried, worked } = view;
  const checked = worked ? `Checked ${when(worked)}.` : "Not checked yet.";
  const said = tried > worked ? `The last check didn't work. ${checked}` : checked;
  if (!version) return `Not made from a release. ${said}`;
  if (!release) return `Made after that release. ${said}`;
  if (newest) return `Installed. ${said}`;
  return worked && tried <= worked ? `Up to date. ${said}` : said;
}

/** All of it on one line, so that a step that fails stops the rest. */
export const commandLine = (commands: string[]) => commands.join(" && ");
