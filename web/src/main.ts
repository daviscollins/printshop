import "./styles/index.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { paintTextures } from "./desk/textures";

// Safari only has Temporal in its newest versions, if at all, so the others download a stand-in first
if (!("Temporal" in globalThis)) await import("temporal-polyfill/global");

paintTextures();
mount(App, { target: document.body });
