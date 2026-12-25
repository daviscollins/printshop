// Opening the cards of projects and files.
import { fromOldLink, linkedProject, projectUrl } from "../lib/address";
import { entered } from "../lib/back";
import { dialog } from "../lib/dialog.svelte";
import { slug } from "../lib/format";
import { morph } from "../lib/morph";
import { shop } from "../store.svelte";
import LooseCard from "./LooseCard.svelte";
import ProjectCard from "./ProjectCard.svelte";
import { findProject, printing } from "./projects";

/** Which project's card is open, so its drawer stays open too. */
export const drawers = $state<{ open: string | null }>({ open: null });

/** Opens the project the address links to, once the projects are here. */
export function openFromUrl() {
  const link = linkedProject(location.pathname);
  if (!link || dialog.isOpen) return;
  shop.showTab("projects"); // so closing the card leaves the plain tab behind
  const project = shop.projects?.projects?.find(p => slug(p.id) === link);
  if (project) openProject(project.id);
}

/** An old link was put in the address bar while the page was open. */
export function followOldLink() {
  const url = fromOldLink(location.hash);
  if (url) location.replace(url);
}

/** The open project got another name. */
export function followRename(id: string) {
  drawers.open = id;
  entered(dialog, projectUrl(id));
}

/** Opens a project's card. `version` is the path of a file to show in it. */
export function openProject(id: string, { from, version }: { from?: HTMLElement | null; version?: string } = {}) {
  if (!findProject(id)) return;
  morph(
    from,
    () => document.querySelector("#pcover .mat"),
    () => {
      dialog.open(
        ProjectCard,
        { id, version },
        { size: "wide", url: projectUrl(id), onclose: () => (drawers.open = null) },
      );
      drawers.open = id;
    },
  );
}

export function openPrintingProject() {
  const now = printing();
  if (!now) return;
  shop.showTab("projects");
  openProject(now.project.id);
}

export const openLoose = (path: string) => dialog.open(LooseCard, { path }, { size: "wide one" });
