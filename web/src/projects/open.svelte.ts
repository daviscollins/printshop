// Opening the cards of projects, groups and files.
import { SvelteSet } from "svelte/reactivity";
import { fromOldLink, linkedProject, projectUrl } from "../lib/address";
import { dialog } from "../lib/dialog.svelte";
import { morph } from "../lib/morph";
import { shop } from "../store.svelte";
import GroupCard from "./GroupCard.svelte";
import { addresses, groupsOf } from "./groups";
import LooseCard from "./LooseCard.svelte";
import ProjectCard from "./ProjectCard.svelte";
import { findProject, printing } from "./projects";

/** The projects and groups whose cards are open, also under another, so their drawers stay open too. */
export const drawers = new SvelteSet<string>();

const ids = () => (shop.projects?.projects ?? []).map(p => p.id);
/** It may be so new that it isn't among the projects yet. */
const urlOf = (id: string) => projectUrl(addresses([...ids(), id]).get(id)!);

/** Opens the project or group the address links to, once the projects are here. */
export function openFromUrl() {
  const link = linkedProject(location.pathname);
  if (!link || dialog.isOpen) return;
  shop.showTab("projects"); // so closing the card leaves the plain tab behind
  const found = [...addresses(ids())].find(([, address]) => address === link);
  if (found) openAny(found[0]);
}

/** An old link was put in the address bar while the page was open. */
export function followOldLink() {
  const url = fromOldLink(location.hash);
  if (url) location.replace(url);
}

/** The open project got another name, or is in another group. */
export function followRename(before: string, id: string) {
  drawers.delete(before);
  drawers.add(id);
  dialog.renamed(id, urlOf(id));
}

/** What a card had open, for when it's back after another was on top of it. */
export interface Kept {
  id?: string;
  /** The files that were folded open. */
  open?: SvelteSet<string>;
  /** Where the cart was. */
  at?: number;
}

interface Opening {
  from?: HTMLElement | null;
  /** The path of a file to show in it. */
  file?: string;
  /** It leads back to the card that's open now. */
  over?: boolean;
}

/** Opens a project's card. */
export function openProject(id: string, { from, file, over }: Opening = {}) {
  if (!findProject(id)) return;
  const kept: Kept = {};
  morph(
    from,
    () => document.querySelector("#pcover .mat"),
    () => {
      const onclose = () => drawers.delete(kept.id ?? id);
      dialog.open(ProjectCard, { id, file, kept }, { size: "wide", url: urlOf(id), about: id, onclose, over });
      drawers.add(id);
    },
  );
}

export function openGroup(id: string, { over }: Opening = {}) {
  if (!groupsOf(ids()).includes(id)) return;
  const onclose = () => drawers.delete(id);
  dialog.open(GroupCard, { id, kept: {} }, { size: "wide", url: urlOf(id), about: id, onclose, onlyShows: true, over });
  drawers.add(id);
}

const openAny = (id: string, how?: Opening) => (findProject(id) ? openProject(id, how) : openGroup(id, how));

/** Goes to one of the groups that the open card is in: back to it if that's where this was opened from. */
export function goTo(id: string) {
  if (!dialog.backTo(id)) openAny(id, { over: true });
}

export function openPrintingProject() {
  const now = printing();
  if (!now) return;
  shop.showTab("projects");
  openProject(now.project.id);
}

export const openLoose = (path: string) => dialog.open(LooseCard, { path }, { size: "wide one" });
