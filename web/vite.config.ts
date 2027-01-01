import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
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

const git = (...command: string[]) => {
  try {
    return execFileSync("git", command, { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim();
  } catch {
    return ""; // no git, or no such thing
  }
};
const isIn = (commit: string) => {
  try {
    execFileSync("git", ["merge-base", "--is-ancestor", commit, "HEAD"], { stdio: "ignore" });
    return true;
  } catch {
    return false;
  }
};

/** The newest release that the code being built comes after, or "". */
function releaseBefore() {
  const tags = git("tag", "--list", "v*", "--sort=-version:refname").split("\n");
  const versions = tags.filter(tag => /^v\d+\.\d+\.\d+$/.test(tag));
  // A release is tagged on main, on a merge that dev never gets. Its second parent is the commit on dev it was made from.
  return versions.find(tag => isIn(`${tag}^{commit}`) || isIn(`${tag}^2`))?.slice(1) ?? "";
}

// Which version this is, for server/printshop/src/updates.rs. release.sh gives the number; any other build isn't a release.
const versionFile = {
  name: "version-file",
  generateBundle(this: { emitFile: (file: { type: "asset"; fileName: string; source: string }) => void }) {
    const release = process.env.PRINTSHOP_RELEASE;
    const source = JSON.stringify({ version: release || releaseBefore(), release: !!release });
    this.emitFile({ type: "asset", fileName: "version.json", source });
  },
};

/** What the demo says it is. The live one is built from main, where the finished page tells, with or without the tags. */
function demoVersion() {
  try {
    const page = JSON.parse(readFileSync(new URL("../app/dist/version.json", import.meta.url), "utf8"));
    if (page.release) return page.version as string;
  } catch {
    // dev doesn't have the finished page
  }
  return releaseBefore() || "1.0.0";
}

export default defineConfig(({ mode }) => ({
  define: { DEMO_VERSION: JSON.stringify(demoVersion()) },
  plugins: [svelte(), mode === "demo" ? demoEntry : versionFile],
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
