import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vitest/config";

// While developing, everything except the page itself comes from a running printshop.
// That's the real one unless PRINTSHOP_API says otherwise, so saving in the dev page saves for real.
const server = process.env.PRINTSHOP_API ?? "http://127.0.0.1:8098";
const paths = [
  "/api",
  "/thumb",
  "/photo",
  "/file",
  "/save",
  "/get",
  "/icon",
  "/apple-touch-icon.png",
  "/app.webmanifest",
];

// The demo is the same page with made-up data instead of a server (src/demo/), for any static host.
const demoEntry = {
  name: "demo-entry",
  transformIndexHtml: {
    order: "pre" as const,
    handler: (html: string) => html.replace("/src/main.ts", "/src/demo/main.ts"),
  },
};

export default defineConfig(({ mode }) => ({
  plugins: [svelte(), mode === "demo" && demoEntry],
  publicDir: mode === "demo" ? "demo/public" : false,
  server: {
    host: "127.0.0.1",
    // The demo must never reach the real printshop
    proxy: mode === "demo" ? undefined : Object.fromEntries(paths.map(p => [p, server])),
  },
  build: {
    outDir: mode === "demo" ? "dist-demo" : "../app/dist", // the server serves app/dist
    emptyOutDir: true,
    target: "esnext",
    cssMinify: false, // the stylesheet leans on very new CSS, so it's shipped exactly as written
  },
  test: { include: ["src/**/*.test.ts"] },
}));
