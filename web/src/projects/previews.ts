// Small pictures the server can't make itself. The owner's page makes them in the background, and the server keeps them.
import { fileUrl, post } from "../lib/api";
import { GUEST, sleep } from "../lib/browser";
import { dialog } from "../lib/dialog.svelte";
import { loadProjects, shop } from "../store.svelte";
import type { ProjectFile } from "../types";
import { canShow3d } from "../viewer/gpu";
import { isDrawable, loadModel } from "../viewer/models";
import { fileLooks } from "../viewer/palette";
import { ModelView } from "../viewer/view";
import { drawers } from "./open.svelte";
import { isVideo, versionsOf } from "./projects";

const WIDTH = 560;
const MAX_HEIGHT = 1400;
/** 64 KB of JPEG, sent as text. The server takes up to 100 KB in all. */
const MAX_TEXT = 86_000;
const QUALITIES = [0.82, 0.7, 0.55, 0.4];
const MAX_MODEL = 40e6;

/** The data of a data: URL, without the part that says what it is. */
const dataOf = (url: string) => url.split(",")[1];

/** A JPEG that's small enough to send, or "". */
function toJpeg(source: CanvasImageSource, width: number, height: number) {
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = Math.min(height, MAX_HEIGHT);
  const context = canvas.getContext("2d")!;
  context.fillStyle = "#fff";
  context.fillRect(0, 0, canvas.width, canvas.height);
  context.drawImage(source, 0, 0, width, height);
  for (const quality of QUALITIES) {
    const data = dataOf(canvas.toDataURL("image/jpeg", quality));
    if (data.length < MAX_TEXT) return data;
  }
  return "";
}

/** The frame a video is on. */
export function stillOf(video: HTMLVideoElement) {
  const scale = Math.min(1, WIDTH / video.videoWidth);
  return toJpeg(video, Math.round(video.videoWidth * scale), Math.round(video.videoHeight * scale));
}

async function shrinkPhoto(path: string) {
  const response = await fetch(fileUrl(path));
  if (!response.ok) return "";
  const picture = await createImageBitmap(await response.blob(), { resizeWidth: WIDTH, resizeQuality: "high" });
  try {
    return toJpeg(picture, picture.width, picture.height);
  } finally {
    picture.close();
  }
}

async function shrinkVideo(path: string) {
  const video = document.createElement("video");
  video.muted = video.playsInline = true;
  video.preload = "auto";
  const next = (event: string) =>
    new Promise<void>((resolve, reject) => {
      video.addEventListener(event, () => resolve(), { once: true });
      video.addEventListener("error", () => reject(new Error("That video can't be read")), { once: true });
      setTimeout(() => reject(new Error("That video took too long")), 12_000);
    });
  try {
    const loaded = next("loadeddata");
    video.src = fileUrl(path);
    await loaded;
    const seeked = next("seeked");
    video.currentTime = Math.min(0.5, (video.duration || 1) / 2);
    await seeked;
    return stillOf(video);
  } finally {
    video.removeAttribute("src");
    video.load();
  }
}

export async function keepSmallCopy(f: ProjectFile, small: string) {
  if (!small) return;
  await post("/api/project/small", { path: f.path, small }).catch(e => console.warn("Small copy:", f.name, e));
  await loadProjects();
}

/** Draws a model that has no picture inside, by showing it off screen until it's done. */
async function drawModel(f: ProjectFile) {
  const model = await loadModel(f);
  const canvas = document.createElement("canvas");
  canvas.style.cssText =
    "position:fixed;left:0;top:0;width:300px;height:270px;opacity:.001;pointer-events:none;z-index:-1";
  document.body.append(canvas);
  let view: ModelView | undefined;
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    return await new Promise<string>((resolve, reject) => {
      timer = setTimeout(() => reject(new Error("It took too long")), 30_000);
      ModelView.create(canvas, {
        onDesk: true,
        maxDensity: 1.4,
        pitch: 0.62,
        yaw: -0.62,
        fov: 0.36,
        pad: 0.86,
        onlost: () => reject(new Error("The graphics restarted")),
        onsettled: () => {
          // A WebGPU canvas can only be read right after it's drawn, so copy it first
          const copy = document.createElement("canvas");
          copy.width = canvas.width;
          copy.height = canvas.height;
          copy.getContext("2d")!.drawImage(canvas, 0, 0);
          resolve(dataOf(copy.toDataURL("image/png")));
        },
      }).then(created => {
        view = created;
        view.show(model, fileLooks(f, model.info));
      }, reject);
    });
  } finally {
    clearTimeout(timer);
    view?.close();
    canvas.remove();
  }
}

/** Fingerprints of what was tried already, so a file that can't be drawn isn't tried again and again. */
const tried = new Set<string>();
let working = false;

/** Makes whatever is missing: small copies of photos first, then pictures of models. */
export async function makePreviews() {
  if (GUEST || working || !shop.projects?.on) return;
  working = true;
  let made = 0;

  const make = async (key: string, f: ProjectFile, send: () => Promise<boolean>) => {
    tried.add(key);
    try {
      if (await send()) made++;
    } catch (e) {
      console.warn("Preview:", f.name, e);
    }
  };

  try {
    const { projects, loose } = shop.projects;
    // The open project first, then what's on the front of a drawer
    const photos = projects
      .flatMap(p =>
        p.files.map(file => ({ file, order: p.id === drawers.open ? 0 : p.photo?.path === file.path ? 1 : 2 })),
      )
      .sort((a, b) => a.order - b.order);
    for (const { file: f } of photos) {
      if (!f.shot || f.shot.small || f.cloud || tried.has(f.shot.key)) continue;
      if (document.hidden) return;
      await sleep(350); // leaves room for everything else the page is doing
      await make(f.shot.key, f, async () => {
        const small = await (isVideo(f.name) ? shrinkVideo : shrinkPhoto)(f.path);
        if (small) await post("/api/project/small", { path: f.path, small });
        return !!small;
      });
    }

    if (!canShow3d()) return;
    for (const f of [...projects.flatMap(versionsOf), ...loose]) {
      if (f.thumb || !f.sha || tried.has(f.sha) || !isDrawable(f) || f.size > MAX_MODEL) continue;
      if (document.hidden || dialog.isOpen || shop.tab !== "projects") return;
      await make(f.sha, f, async () => {
        await post("/api/project/preview", { sha: f.sha, png: await drawModel(f) });
        return true;
      });
    }
  } finally {
    working = false;
    if (made) loadProjects();
  }
}
