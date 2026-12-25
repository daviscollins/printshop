// The entry point of the demo build (`npm run build:demo`): the real page, with a stand-in for the server.
import { demoFetch } from "./server";

window.fetch = demoFetch(window.fetch.bind(window));
await import("../main");

const note = document.createElement("footer");
note.id = "who"; // styled like the footer that says who's signed in
note.innerHTML =
  '<span>A demo with made-up data. Changes are gone when you reload. <a href="https://github.com/daviscollins/printshop">Source on GitHub</a></span>';
document.querySelector(".wall .wrap")?.append(note);
