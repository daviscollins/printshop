import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";

export default {
  preprocess: vitePreprocess(),
  // Without this, a component that happens to use no runes is compiled in Svelte 4's mode, which re-renders differently
  compilerOptions: { runes: true },
};
