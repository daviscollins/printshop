import { beforeEach, expect, test, vi } from "vitest";
import type { ProjectFile } from "../types";
import type { ModelInfo, ReadRequest, ReadResult } from "./types";

const card = vi.hoisted(() => ({ gpu: vi.fn() }));
vi.mock("./gpu", () => ({ gpu: card.gpu, whenLost: () => {} }));

const encoder = {
  beginComputePass: () => ({ setPipeline() {}, setBindGroup() {}, dispatchWorkgroups() {}, end() {} }),
  finish() {},
};
const madeUpCard = {
  device: {
    limits: { maxStorageBufferBindingSize: 1e9 },
    createCommandEncoder: () => encoder,
    queue: { submit() {}, onSubmittedWorkDone: async () => {} },
  },
  buffer: () => ({ destroy() {} }),
  filledBuffer: () => ({ destroy() {} }),
  group() {},
  pipelines: { gather: { getBindGroupLayout() {} }, finish: { getBindGroupLayout() {} } },
};

/** Answers every file with one triangle on each of two plates. */
class Reader {
  onmessage?: (e: { data: ReadResult }) => void;
  postMessage({ id }: ReadRequest) {
    const plate = {
      vertices: new Float32Array(12),
      triangles: new Uint32Array(3),
      size: [1, 1, 1],
      slots: [0],
      number: 1,
    };
    const model = { plates: [plate, { ...plate, number: 2 }] } as unknown as ModelInfo;
    queueMicrotask(() => this.onmessage?.({ data: { id, model } }));
  }
}

const file = { path: "cup/cup.3mf", mtime: 1, ext: "3mf" } as ProjectFile;
const download = vi.fn();
let loadModel: typeof import("./models").loadModel;

beforeEach(async () => {
  vi.resetModules();
  vi.stubGlobal("Worker", Reader);
  vi.stubGlobal("GPUBufferUsage", {});
  vi.stubGlobal("fetch", download);
  download.mockReset().mockImplementation(async () => new Response(new Uint8Array(8)));
  card.gpu.mockReset().mockResolvedValue(madeUpCard);
  ({ loadModel } = await import("./models"));
});

test("a file is fetched while the graphics are still being set up", async () => {
  let start = (_: unknown) => {};
  card.gpu.mockReturnValue(new Promise(resolve => (start = resolve)));
  const loading = loadModel(file);
  await vi.waitFor(() => expect(download).toHaveBeenCalledOnce());
  start(madeUpCard);
  expect((await loading).count).toBe(3);
});

test("a model that's on the graphics card isn't fetched again", async () => {
  const model = await loadModel(file);
  expect(await loadModel(file)).toBe(model);
  expect(download).toHaveBeenCalledOnce();
});

test("a plate can be picked once the file has been read, and another needs no second download", async () => {
  const second = await loadModel(file, ({ plates }) => plates.findIndex(p => p.number === 2));
  expect(second.plate).toBe(1);
  expect(await loadModel(file, 1)).toBe(second);
  expect((await loadModel(file)).plate).toBe(0);
  expect((await loadModel(file, 9)).plate).toBe(1);
  expect(download).toHaveBeenCalledOnce();
});

test("either one failing is reported, and trying again works", async () => {
  card.gpu.mockRejectedValueOnce(new Error("no graphics"));
  await expect(loadModel(file)).rejects.toThrow("no graphics");
  await expect(loadModel(file)).resolves.toBeTruthy();

  download.mockRejectedValueOnce(new Error("no file"));
  const other = { ...file, path: "cup/lid.3mf" };
  await expect(loadModel(other)).rejects.toThrow("no file");
  await expect(loadModel(other)).resolves.toBeTruthy();
});
