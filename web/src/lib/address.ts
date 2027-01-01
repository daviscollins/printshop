// The page's addresses: "/" is filament, then "/usage" (its counter's card), "/equipment", "/projects" and
// "/projects/floppy-eggs".
// The server sends the page for each of them (is_page in server/printshop/src/page.rs).
import { slug } from "./format";

export const projectUrl = (name: string) => "/projects/" + encodeURIComponent(slug(name));

/** The card with the filament that was used, on the filament tab. */
export const USAGE_URL = "/usage";

/** The tab's own address, whatever is open over it. */
export const tabUrl = (pathname: string) => (pathname === USAGE_URL ? "/" : "/" + pathname.split("/")[1]);

/** The project an address links to, as a slug, or "". */
export function linkedProject(pathname: string) {
  const link = /^\/projects\/([^/]+)/.exec(pathname)?.[1];
  try {
    return link ? slug(decodeURIComponent(link)) : "";
  } catch {
    return ""; // not a link this page made
  }
}

/** Links used to look like "/#projects/floppy%20eggs". Gives the address they have now, or "" for anything else. */
export function fromOldLink(hash: string) {
  const [, tab, rest] = /^#(projects|equipment|accessories)(\/.+)?$/.exec(hash) ?? [];
  if (!tab) return "";
  const project = tab === "projects" && linkedProject("/projects" + (rest ?? ""));
  return project ? projectUrl(project) : tab === "projects" ? "/projects" : "/equipment";
}
