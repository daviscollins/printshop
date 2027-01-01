// Model files, read once and kept: the file in the browser's cache, its contents in memory, and its mesh on the graphics card.
import { fileUrl } from "../lib/api";
import type { ProjectFile } from "../types";
import { gpu, whenLost, type Gpu } from "./gpu";
import type { ModelInfo, ReadRequest, ReadResult, Vec3 } from "./types";

const KEEP = { cached: 14, read: 4, onCard: 5 };
/** The largest file that's drawn without being asked for, in bytes. It counts every plate, so one plate can be far less. */
export const MAX_UNASKED = 40e6;

/** One plate of a model, ready to draw. */
export interface GpuModel {
  key: string;
  /** Its place in the list of plates. */
  plate: number;
  info: ModelInfo;
  size: Vec3;
  slots: number[];
  checksum: number;
  /** How many corners to draw. */
  count: number;
  positions: GPUBuffer;
  normals: GPUBuffer;
  indices: GPUBuffer;
  /** How many views are showing it, so it isn't thrown away. */
  users: number;
}

/** Whether a file can be shown in 3D at all. STEP files can't. */
export const isDrawable = (f: ProjectFile) => !f.cloud && /^(3mf|stl)$/.test(f.ext);
const fingerprint = (f: ProjectFile) => f.sha ?? f.path + f.mtime;

/** Moves an entry to the end, so the first ones are the ones that weren't used for longest. */
function recent<K, V>(map: Map<K, V>, key: K) {
  const value = map.get(key);
  if (value !== undefined) {
    map.delete(key);
    map.set(key, value);
  }
  return value;
}

// ── Reading, in a worker ──

let worker: Worker | undefined;
let lastId = 0;
const waiting = new Map<number, (result: ReadResult) => void>();

function parse(buffer: ArrayBuffer, ext: string): Promise<ModelInfo> {
  if (!worker) {
    worker = new Worker(new URL("./reader.worker.ts", import.meta.url), { type: "module" });
    worker.onmessage = ({ data }: MessageEvent<ReadResult>) => {
      waiting.get(data.id)?.(data);
      waiting.delete(data.id);
    };
    worker.onerror = () => {
      // it didn't load, so nothing that's waiting will get an answer
      for (const [id, done] of waiting) done({ id, error: "The model reader didn't load" });
      waiting.clear();
      worker = undefined;
    };
  }
  const id = ++lastId;
  const request: ReadRequest = { id, buffer, ext };
  return new Promise((resolve, reject) => {
    waiting.set(id, result => ("error" in result ? reject(new Error(result.error)) : resolve(result.model)));
    worker!.postMessage(request, [buffer]);
  });
}

async function download(f: ProjectFile): Promise<ArrayBuffer> {
  if (!f.sha) return (await fetchFile(fileUrl(f.path))).arrayBuffer();
  const url = `/save/${f.sha}/m.${f.ext}`; // named after what's in it, so it never changes
  const cache = await globalThis.caches?.open("models").catch(() => undefined);
  const cached = await cache?.match(url);
  if (cached) return cached.arrayBuffer();
  const response = await fetchFile(url).catch(() => fetchFile(fileUrl(f.path)));
  if (cache) {
    cache
      .put(url, response.clone())
      .then(() => cache.keys())
      .then(keys => Promise.all(keys.slice(0, -KEEP.cached).map(old => cache.delete(old))))
      .catch(() => {}); // full, or blocked
  }
  return response.arrayBuffer();
}

async function fetchFile(url: string) {
  const response = await fetch(url);
  if (response.ok) return response;
  const { error } = await response.json().catch(() => ({}));
  throw new Error(error || "That file didn't load");
}

const reads = new Map<string, Promise<ModelInfo>>();
function read(f: ProjectFile): Promise<ModelInfo> {
  const key = fingerprint(f);
  const known = recent(reads, key);
  if (known) return known;
  const reading = download(f).then(buffer => parse(buffer, f.ext));
  reads.set(key, reading);
  reading.catch(() => reads.delete(key));
  for (const old of [...reads.keys()].slice(0, -KEEP.read)) reads.delete(old);
  return reading;
}

// ── On the graphics card ──

const loaded = new Map<string, GpuModel>();
whenLost(() => loaded.clear());

/** Loads one plate of a file: its place in the list, or what picks it once the file has been read. */
export async function loadModel(f: ProjectFile, pick: number | ((info: ModelInfo) => number) = 0): Promise<GpuModel> {
  const file = fingerprint(f) + "/";
  const onCard = [...loaded.values()].find(m => m.key.startsWith(file));
  // Side by side, since both can take a while
  const [card, info] = await Promise.all([gpu(), onCard?.info ?? read(f)]);
  const plate = Math.min(typeof pick === "number" ? pick : pick(info), info.plates.length - 1);
  const key = file + plate;
  const known = recent(loaded, key); // it may have been loaded while this was reading
  if (known) return known;

  const model = send(card, key, info, plate);
  loaded.set(key, model);
  for (const [oldKey, old] of loaded) {
    if (loaded.size <= KEEP.onCard) break;
    if (old.users || old === model) continue;
    loaded.delete(oldKey);
    for (const buffer of [old.positions, old.normals, old.indices]) buffer.destroy();
  }
  return model;
}

function send(
  { device, buffer, filledBuffer, group, pipelines }: Gpu,
  key: string,
  info: ModelInfo,
  plate: number,
): GpuModel {
  const mesh = info.plates[plate];
  const limit = device.limits.maxStorageBufferBindingSize;
  if (mesh.vertices.byteLength > limit || mesh.triangles.byteLength > limit)
    throw new Error("This model is too big to show on this device");

  const { VERTEX, INDEX, STORAGE, UNIFORM } = GPUBufferUsage;
  const vertexCount = mesh.vertices.length / 4;
  const triangleCount = mesh.triangles.length / 3;
  const positions = filledBuffer(mesh.vertices, VERTEX | STORAGE);
  const indices = filledBuffer(mesh.triangles, INDEX | STORAGE);
  const normals = buffer(vertexCount * 16, VERTEX | STORAGE);

  // Smooth normals: each triangle adds its direction to its corners, then each corner averages them
  const sums = buffer(vertexCount * 12, STORAGE);
  const counts = filledBuffer(new Uint32Array([triangleCount, vertexCount, 0, 0]), UNIFORM);
  const encoder = device.createCommandEncoder();
  const pass = encoder.beginComputePass();
  const run = (pipeline: GPUComputePipeline, items: number, bindGroup: GPUBindGroup) => {
    const groups = Math.ceil(items / 128);
    pass.setPipeline(pipeline);
    pass.setBindGroup(0, bindGroup);
    pass.dispatchWorkgroups(Math.min(groups, 65535), Math.ceil(groups / 65535));
  };
  run(
    pipelines.gather,
    triangleCount,
    group(pipelines.gather.getBindGroupLayout(0), { 0: positions, 1: indices, 2: sums, 4: counts }),
  );
  run(pipelines.finish, vertexCount, group(pipelines.finish.getBindGroupLayout(0), { 2: sums, 3: normals, 4: counts }));
  pass.end();
  device.queue.submit([encoder.finish()]);
  device.queue.onSubmittedWorkDone().then(() => {
    sums.destroy();
    counts.destroy();
  });

  return {
    key,
    plate,
    info,
    size: mesh.size,
    slots: mesh.slots,
    checksum: mesh.checksum,
    count: mesh.triangles.length,
    positions,
    normals,
    indices,
    users: 0,
  };
}
