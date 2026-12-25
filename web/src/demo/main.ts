// The entry point of the demo build (`npm run build:demo`): the real page, with a stand-in for the server.
import { linkedProject } from "../lib/address";
import { demoFetch } from "./server";
import { SOURCE } from "./source";

window.fetch = demoFetch(window.fetch.bind(window));
await import("../main");

const note = document.createElement("footer");
note.id = "who"; // styled like the footer that says who's signed in
note.innerHTML = `<span>A demo with made-up data. Changes are gone when you reload. <a href="${SOURCE}">Source on GitHub</a></span>`;
document.querySelector(".wall .wrap")?.append(note);

// A link to a project opens that project instead
if (!linkedProject(location.pathname)) {
  const [{ dialog }, { default: Welcome }] = await Promise.all([
    import("../lib/dialog.svelte"),
    import("./Welcome.svelte"),
  ]);
  dialog.open(Welcome, {});
}
