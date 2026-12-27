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

// A fresh install to walk through, and the way back: reloading brings the filled demo again
const toggle = document.createElement("button");
toggle.className = "linkish etch";
toggle.textContent = "Start as a fresh install";
let isFresh = false;
toggle.addEventListener("click", async () => {
  if (isFresh) return location.assign("/");
  await (await import("./fresh")).freshStart();
});
addEventListener("demo-fresh", () => {
  isFresh = true;
  toggle.textContent = "Back to the filled demo";
});
note.prepend(toggle);

// A link to a project opens that project instead
if (!linkedProject(location.pathname)) {
  const [{ dialog }, { default: Welcome }] = await Promise.all([
    import("../lib/dialog.svelte"),
    import("./Welcome.svelte"),
  ]);
  dialog.open(Welcome, {});
}
