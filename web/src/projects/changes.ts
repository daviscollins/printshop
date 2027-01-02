// Changing projects and their files on the server.
import { messageOf, post, upload } from "../lib/api";
import { ON_MAC, sleep } from "../lib/browser";
import { plural } from "../lib/format";
import { helperLink } from "../lib/helper";
import { toast } from "../lib/toast.svelte";
import { attempt, loadProjects } from "../store.svelte";
import type { ProjectFile } from "../types";
import { nameOf } from "./groups";

/** Sends a change, then shows the result. */
export async function change<T>(path: string, body: object): Promise<T> {
  const result = await post<T>(path, body);
  await loadProjects();
  return result;
}

/** Copies files into a project's folder. `onadded` gets the path of each one before it shows up. */
export async function addFiles(project: string, files: File[], onadded?: (path: string) => void) {
  let added = 0;
  for (const file of files) {
    toast("Adding " + file.name);
    try {
      const { name } = await upload<{ name: string }>(
        "/api/project/upload?" + new URLSearchParams({ project, name: file.name }),
        file,
        "That didn't upload",
      );
      onadded?.(`${project}/${name}`);
      added++;
    } catch (e) {
      toast(`${file.name}: ${messageOf(e)}`);
      await sleep(1800); // long enough to read before the next one
    }
  }
  await loadProjects();
  if (added) toast(`${plural(added, "file")} added to ${nameOf(project)}`);
}

export const opensInStudio = (f: ProjectFile) => ON_MAC && !f.cloud && f.ext === "3mf";

/** Opens the project's own file in Bambu Studio, through printshop Helper. */
export const openWithHelper = (f: ProjectFile) => {
  location.href = helperLink(f.path);
};

/** Opens a copy in Bambu Studio, which downloads it from a link that works for five minutes. */
export const openInStudio = (f: ProjectFile) =>
  attempt(async () => {
    const { url } = await post<{ url: string }>("/api/project/link", { path: f.path });
    // Bambu Studio may not trust the certificate made for the home network, and plain http always works there
    const origin = location.origin.replace(/^https:(?=\/\/printshop\.local$)/, "http:");
    location.href = "bambustudioopen://" + encodeURIComponent(origin + url);
  });
