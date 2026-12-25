// The graphics device, and everything on it that all views share.
import floodShader from "./flood.wgsl?raw";
import normalsShader from "./normals.wgsl?raw";
import sceneShader from "./scene.wgsl?raw";

const { VERTEX, FRAGMENT } = globalThis.GPUShaderStage ?? { VERTEX: 0, FRAGMENT: 0 };

let noAdapter = false;
/** Whether this device can show models. Needs WebGPU, which needs https. */
export const canShow3d = () => !!navigator.gpu && !noAdapter;

/** The size of the cut map, which shows where walls and infill go on the layer that's cut through. */
export const CUT_MAP = 1024;

async function createGpu() {
  const adapter = await navigator.gpu.requestAdapter({ powerPreference: "high-performance" });
  if (!adapter) {
    noAdapter = true;
    throw new Error("This device can't show 3D models");
  }
  const device = await adapter.requestDevice({
    requiredLimits: {
      maxBufferSize: Math.min(adapter.limits.maxBufferSize, 2 ** 29),
      maxStorageBufferBindingSize: Math.min(adapter.limits.maxStorageBufferBindingSize, 2 ** 28),
    },
  });
  device.onuncapturederror = e => console.error("WebGPU:", e.error.message);

  const canvasFormat = navigator.gpu.getPreferredCanvasFormat();
  const drawing = device.createShaderModule({ code: sceneShader });

  // Group 0 is the uniforms; group 1 is the shadow maps, the other version's outline and the cut map
  const sceneGroup = device.createBindGroupLayout({
    entries: [{ binding: 0, visibility: VERTEX | FRAGMENT, buffer: {} }],
  });
  const mapsGroup = device.createBindGroupLayout({
    entries: [
      { binding: 0, visibility: FRAGMENT, texture: { sampleType: "depth" } },
      { binding: 1, visibility: FRAGMENT, texture: { sampleType: "depth" } },
      { binding: 2, visibility: FRAGMENT, sampler: { type: "comparison" } },
      { binding: 3, visibility: FRAGMENT, texture: { sampleType: "unfilterable-float" } },
      { binding: 4, visibility: FRAGMENT, buffer: { type: "read-only-storage" } },
    ],
  });
  const sceneLayout = device.createPipelineLayout({ bindGroupLayouts: [sceneGroup] });
  const litLayout = device.createPipelineLayout({ bindGroupLayouts: [sceneGroup, mapsGroup] });

  const vec4At = (shaderLocation: number): GPUVertexBufferLayout => ({
    arrayStride: 16,
    attributes: [{ shaderLocation, offset: 0, format: "float32x4" }],
  });
  const positions = vec4At(0);
  const normals = vec4At(1);
  const depth: GPUDepthStencilState = { format: "depth24plus", depthWriteEnabled: true, depthCompare: "less" };
  const shadow: GPUDepthStencilState = {
    format: "depth32float",
    depthWriteEnabled: true,
    depthCompare: "less",
    depthBias: 2,
    depthBiasSlopeScale: 2.2,
  };
  const light: GPUColorTargetState = { format: "rgba16float" };

  const solid = (
    layout: GPUPipelineLayout,
    vertex: string,
    buffers: GPUVertexBufferLayout[],
    fragment: string,
    targets: GPUColorTargetState[],
    depthStencil: GPUDepthStencilState,
  ) =>
    device.createRenderPipelineAsync({
      layout,
      vertex: { module: drawing, entryPoint: vertex, buffers },
      fragment: { module: drawing, entryPoint: fragment, targets },
      primitive: { topology: buffers.length ? "triangle-list" : "triangle-strip" },
      depthStencil,
    });
  const fullScreen = (fragment: string, target: GPUColorTargetState) =>
    device.createRenderPipelineAsync({
      layout: "auto",
      vertex: { module: drawing, entryPoint: "vsFull" },
      fragment: { module: drawing, entryPoint: fragment, targets: [target] },
    });
  const normalsModule = device.createShaderModule({ code: normalsShader });
  const floodModule = device.createShaderModule({ code: floodShader });
  const compute = (module: GPUShaderModule, entryPoint: string) =>
    device.createComputePipelineAsync({ layout: "auto", compute: { module, entryPoint } });
  const average: GPUBlendComponent = { srcFactor: "constant", dstFactor: "one-minus-constant" };

  const [lamp, sky, cutMap, mesh, ghost, mat, accumulate, show, showHdr, gather, finish, seed, step, measure] =
    await Promise.all([
      solid(sceneLayout, "vsLamp", [positions], "fsShadow", [], shadow),
      solid(sceneLayout, "vsSky", [positions], "fsShadow", [], shadow),
      solid(sceneLayout, "vsMap", [positions], "fsMap", [{ format: "r8unorm" }], depth),
      solid(litLayout, "vs", [positions, normals], "fs", [light], depth),
      solid(sceneLayout, "vs", [positions, normals], "fsGhost", [light], depth),
      solid(litLayout, "vsMat", [], "fsMat", [light], depth),
      fullScreen("fsCopy", { ...light, blend: { color: average, alpha: average } }),
      fullScreen("fsShow", { format: canvasFormat }),
      fullScreen("fsShow", light),
      compute(normalsModule, "gather"),
      compute(normalsModule, "finish"),
      compute(floodModule, "seed"),
      compute(floodModule, "step"),
      compute(floodModule, "measure"),
    ]);

  const group = (layout: GPUBindGroupLayout, entries: Record<number, GPUBuffer | GPUTexture | GPUSampler>) =>
    device.createBindGroup({
      layout,
      entries: Object.entries(entries).map(([binding, resource]) => ({
        binding: Number(binding),
        resource:
          resource instanceof GPUBuffer
            ? { buffer: resource }
            : resource instanceof GPUTexture
              ? resource.createView()
              : resource,
      })),
    });

  return {
    device,
    canvasFormat,
    sceneGroup,
    mapsGroup,
    shadowSampler: device.createSampler({ compare: "less-equal", magFilter: "linear", minFilter: "linear" }),
    pipelines: { lamp, sky, cutMap, mesh, ghost, mat, accumulate, show, showHdr, gather, finish, seed, step, measure },
    group,
    buffer(size: number, usage: GPUBufferUsageFlags) {
      return device.createBuffer({ size: Math.max(16, Math.ceil(size / 4) * 4), usage });
    },
    filledBuffer(data: Float32Array<ArrayBuffer> | Uint32Array<ArrayBuffer>, usage: GPUBufferUsageFlags) {
      const buffer = device.createBuffer({ size: Math.max(16, data.byteLength), usage, mappedAtCreation: true });
      new Uint8Array(buffer.getMappedRange()).set(new Uint8Array(data.buffer, data.byteOffset, data.byteLength));
      buffer.unmap();
      return buffer;
    },
  };
}
export type Gpu = Awaited<ReturnType<typeof createGpu>>;

let starting: Promise<Gpu> | null = null;
const onLost = new Set<() => void>();

/** Runs when the graphics device is gone, along with everything that was on it. */
export const whenLost = (callback: () => void) => {
  onLost.add(callback);
  return () => onLost.delete(callback);
};

/** The device, started the first time it's needed. */
export function gpu(): Promise<Gpu> {
  starting ??= createGpu().then(
    started => {
      started.device.lost.then(({ reason }) => {
        starting = null;
        if (reason !== "destroyed") for (const callback of [...onLost]) callback();
      });
      return started;
    },
    e => {
      starting = null; // try again next time
      throw e;
    },
  );
  return starting;
}
