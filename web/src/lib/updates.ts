// What the page says about versions and updates.
import type { Update, UpdateProgress, UpdateReason, UpdateStep, UpdatesView } from "../types";
import { get, post } from "./api";
import { when } from "./format";

export const nameOf = ({ version }: Update) => (version ? `printshop ${version}` : "printshop");

/** One line about where things stand, for Settings. Never says "up to date" on the strength of a check that failed. */
export function standing({ version, release, newest, progress }: Update, view?: Pick<UpdatesView, "tried" | "worked">) {
  if (isRunning(progress)) return `${progress!.to} is being installed.`;
  if (newest) {
    const failed = progress?.to === newest && whatWentWrong(progress);
    return `${newest} is available.${failed ? " The last try didn't work." : ""}`;
  }
  if (!view) return " "; // on its way
  const { tried, worked } = view;
  const checked = worked ? `Checked ${when(worked)}.` : "Not checked yet.";
  const said = tried > worked ? `The last check didn't work. ${checked}` : checked;
  if (!version) return `Version unknown. ${said}`;
  if (!release) return `Has unreleased changes. ${said}`;
  return worked && tried <= worked ? `Up to date. ${said}` : said;
}

/** All of it on one line, so that a step that fails stops the rest. */
export const commandLine = (commands: string[]) => commands.join(" && ");

// ── installing ──

/** What the owner sees of it. `starting` is when printshop is away. */
export const STEPS: { name: string; steps: UpdateStep[] }[] = [
  { name: "Check the release", steps: ["checking"] },
  { name: "Download it", steps: ["downloading"] },
  { name: "Get it ready", steps: ["preparing"] },
  { name: "Restart printshop", steps: ["switching", "starting"] },
];
const RUNNING: UpdateStep[] = [...STEPS.flatMap(s => s.steps), "going-back"];

export const isRunning = (progress?: UpdateProgress | null) => !!progress && RUNNING.includes(progress.step);

/** Away for longer than a restart should take, even one that goes back. */
export const isLongAway = (since: number, now: number) => now - since >= 5 * 60_000;

/** Which of STEPS it's at. Nothing answers while printshop restarts, so then the last thing it said is out of date. */
export const stepAt = ({ step }: UpdateProgress, away: boolean) =>
  away || step === "going-back" ? STEPS.length - 1 : STEPS.findIndex(s => s.steps.includes(step));

const REASONS: Record<UpdateReason, string> = {
  "not-newest": "There's a newer release by now, so install that one.",
  withdrawn: "That release isn't there any more.",
  big: "This release needs something from you, so read its notes and update by hand.",
  "not-a-release": "This copy isn't an official release, so it can't be updated from here.",
  "changed-by-hand": "Some of printshop's own files were changed by hand, and the update would replace them.",
  "not-a-successor": "That release can't be installed over the version you have.",
  "no-projects-folder": "The folder with your projects isn't there. Connect its disk, then try again.",
  "no-docker": "Docker isn't running on the computer that runs printshop.",
  "not-allowed": "This Mac account can't replace the app. Download it again from an administrator's account.",
  offline: "GitHub couldn't be reached. Check the internet connection, then try again.",
  download: "The download didn't work. Try again in a while.",
  build: "The new version couldn't be made ready. Check that the disk isn't full, then try again.",
  switch: "The new version couldn't be put in place. Check that the disk isn't full, then try again.",
  "no-start": "The new version didn't start.",
  "cut-off": "The update was cut off, so try again.",
};

/** What went wrong with the last update and where that leaves printshop, or "" if nothing did. */
export function whatWentWrong(progress?: UpdateProgress | null, app = false) {
  if (!progress || isRunning(progress) || progress.step === "installed") return "";
  const { step, reason, from } = progress;
  const why = Object.hasOwn(REASONS, reason) ? REASONS[reason as UpdateReason] : "Something went wrong.";
  const version = from || "the version you had";
  if (step === "stuck")
    return app
      ? `${why} Going back didn't work either. Download printshop again on the Mac that runs it.`
      : `${why} Going back didn't work either. Run ./setup.sh on the computer that runs printshop.`;
  if (step === "put-back") return `${why} printshop went back to ${version} by itself.`;
  return `${why} You still have ${version}, and nothing changed.`;
}

/** What there is to install. Looked up again if the last try found that it had changed. */
export const latest = async (progress?: UpdateProgress | null) =>
  progress?.reason === "not-newest" || progress?.reason === "withdrawn"
    ? post<UpdatesView>("/api/updates/check").catch(() => get<UpdatesView>("/api/updates"))
    : get<UpdatesView>("/api/updates");
