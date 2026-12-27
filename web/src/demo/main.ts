// The entry point of the demo build (`npm run build:demo`): the real page, with a stand-in for the server.
import { linkedProject } from "../lib/address";
import { sceneInUrl } from "./scenarios";
import { demoFetch } from "./server";
import { SOURCE } from "./source";

window.fetch = demoFetch(window.fetch.bind(window));

// /?scene=wobble opens right there. On the dev site the scenes are always at hand, without the welcome.
const scene = sceneInUrl(location.search);
const showScenes = !!scene || location.hostname === "printshop-dev.local" || location.port === "8095";
if (scene) {
  const headers = { "X-Printshop": "1" };
  await fetch("/api/demo/scene", { method: "POST", headers, body: JSON.stringify({ scene }) });
}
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

if (showScenes) {
  const [{ mount }, { default: Scenes }] = await Promise.all([import("svelte"), import("./Scenes.svelte")]);
  mount(Scenes, { target: document.body, props: { first: scene } });
}

// A link to a project opens that project instead
if (!showScenes && !linkedProject(location.pathname)) {
  const [{ dialog }, { default: Welcome }] = await Promise.all([
    import("../lib/dialog.svelte"),
    import("./Welcome.svelte"),
  ]);
  dialog.open(Welcome, {});
}
