// One canvas showing a model. Draws a quick frame while something moves, then averages many slightly different ones
// into a soft final picture, then nothing until the next touch.
import { dialog } from "../lib/dialog.svelte";
import type { Look } from "../types";
import { CUT_MAP, gpu, whenLost, type Gpu } from "./gpu";
import { along, cross, dot, halton, lightView, lookAt, multiply, normalize, perspective } from "./matrix";
import type { GpuModel } from "./models";
import { paletteOf } from "./palette";
import type { Vec3 } from "./types";

export interface Camera {
  yaw?: number;
  pitch?: number;
  fov?: number;
  /** Below 1 is closer. */
  pad?: number;
}

export interface ViewOptions extends Camera {
  /** Stands on the page's own desk: no mat underneath, and a clear background. */
  onDesk?: boolean;
  /** The most pixels per CSS pixel. */
  maxDensity?: number;
  /** Runs before each frame. Return true to keep moving. */
  tick?: (now: number, elapsed: number) => boolean;
  /** The first picture is drawn: a quick one, that still gets softer. */
  onshown?: () => void;
  /** The final picture is ready. */
  onsettled?: () => void;
  /** The graphics device is gone. This view can't be used anymore. */
  onlost?: () => void;
}

/** Where the camera starts. */
export const START = { yaw: -0.62, pitch: 0.5 };
const SAMPLES = 96;
const UNCUT = 1e9;
const PITCH = { min: -0.12, max: 1.5 };
const ZOOM = { min: 0.12, max: 1.6 };
const clamp = (value: number, { min, max }: { min: number; max: number }) => Math.max(min, Math.min(max, value));

/** The jump sizes of the flood fill that measures how far every spot on the cut is from a wall. */
const FLOOD_STEPS = [512, 256, 128, 64, 32, 16, 8, 4, 2, 1];

/** Where each uniform starts, in floats. The same order as struct U in scene.wgsl. */
const UNIFORM = { view: 0, lamp: 16, sky: 32, scene: 48, palette: 88, length: 216 };

const views = new Set<ModelView>();
document.addEventListener("visibilitychange", () => views.forEach(v => v.request()));
new MutationObserver(() => views.forEach(v => v.touch())).observe(document.documentElement, {
  attributeFilter: ["data-lamp"],
});

/** Everything that depends on the size of the canvas. */
function createTargets(
  { device, buffer, filledBuffer, group, pipelines, sceneGroup, mapsGroup, shadowSampler }: Gpu,
  width: number,
  height: number,
  lampSize: number,
  hdr: boolean,
) {
  const { RENDER_ATTACHMENT, TEXTURE_BINDING } = GPUTextureUsage;
  const { UNIFORM: UNIFORMS, COPY_DST, STORAGE } = GPUBufferUsage;
  const texture = (format: GPUTextureFormat, w: number, h: number, usage = RENDER_ATTACHMENT | TEXTURE_BINDING) =>
    device.createTexture({ size: [w, h], format, usage });
  const cutBuffer = () => buffer(CUT_MAP * CUT_MAP * 4, STORAGE);

  const textures = {
    moving: texture("rgba16float", width, height),
    sample: texture("rgba16float", width, height),
    average: texture("rgba16float", width, height),
    ghost: texture("rgba16float", width, height),
    depth: texture("depth24plus", width, height, RENDER_ATTACHMENT),
    lamp: texture("depth32float", lampSize, lampSize),
    sky: texture("depth32float", 1024, 1024),
    cutMap: texture("r8unorm", CUT_MAP, CUT_MAP),
    cutDepth: texture("depth24plus", CUT_MAP, CUT_MAP, RENDER_ATTACHMENT),
  };
  const buffers = {
    uniforms: buffer(UNIFORM.length * 4, UNIFORMS | COPY_DST),
    show: buffer(16, UNIFORMS | COPY_DST),
    measure: buffer(16, UNIFORMS | COPY_DST),
    floodA: cutBuffer(),
    floodB: cutBuffer(),
    distance: cutBuffer(),
  };
  const steps = FLOOD_STEPS.map((jump, i) => filledBuffer(new Float32Array([jump, i % 2, 0, 0]), UNIFORMS));
  const { floodA, floodB, distance } = buffers;
  const show = hdr ? pipelines.showHdr : pipelines.show;

  return {
    ...textures,
    ...buffers,
    width,
    height,
    showPipeline: show,
    groups: {
      scene: group(sceneGroup, { 0: buffers.uniforms }),
      maps: group(mapsGroup, { 0: textures.lamp, 1: textures.sky, 2: shadowSampler, 3: textures.ghost, 4: distance }),
      show: group(show.getBindGroupLayout(0), { 1: textures.moving, 2: textures.average, 3: buffers.show }),
      accumulate: group(pipelines.accumulate.getBindGroupLayout(0), { 1: textures.sample }),
      seed: group(pipelines.seed.getBindGroupLayout(0), { 0: textures.cutMap, 1: floodA }),
      steps: steps.map(step => group(pipelines.step.getBindGroupLayout(0), { 1: floodA, 2: floodB, 4: step })),
      measure: group(pipelines.measure.getBindGroupLayout(0), { 1: floodA, 3: distance, 4: buffers.measure }),
    },
    destroy() {
      for (const resource of [...Object.values(textures), ...Object.values(buffers), ...steps]) resource.destroy();
    },
  };
}
type Targets = ReturnType<typeof createTargets>;

const clearedDepth = (texture: GPUTexture): GPURenderPassDepthStencilAttachment => ({
  view: texture.createView(),
  depthLoadOp: "clear",
  depthClearValue: 1,
  depthStoreOp: "store",
});
const colorTarget = (texture: GPUTexture, loadOp: GPULoadOp = "clear"): GPURenderPassColorAttachment => ({
  view: texture.createView(),
  loadOp,
  storeOp: "store",
  clearValue: [0, 0, 0, 0],
});

export class ModelView {
  yaw: number;
  pitch: number;
  zoom = 1;
  /** Keeps turning after it's let go, a little slower every frame. */
  spin = { yaw: 0, pitch: 0 };
  held = false;
  /** Everything above this height is cut away. */
  cut = UNCUT;
  /** How hot the layer at the cut looks, and where the nozzle is, from -1 to 1. */
  glow = 0;
  nozzle: [number, number] = [0, 0];

  #canvas: HTMLCanvasElement;
  #options: ViewOptions;
  #gpu: Gpu;
  #context: GPUCanvasContext | null = null;
  #hdr = false;
  #targets: Targets | null = null;
  #model: GpuModel | null = null;
  #other: GpuModel | null = null;
  #palette = paletteOf([]);
  #frame = 0;
  #lastFrame = 0;
  /** How many samples are in the average so far. */
  #samples = 0;
  #moved = true;
  #shown = false;
  #visible = true;
  /** Which cut the cut map shows. */
  #mappedCut = "";
  #cleanUp: (() => void)[] = [];

  private constructor(card: Gpu, canvas: HTMLCanvasElement, options: ViewOptions) {
    this.#gpu = card;
    this.#canvas = canvas;
    this.#options = options;
    this.yaw = options.yaw ?? START.yaw;
    this.pitch = options.pitch ?? START.pitch;

    const seen = new IntersectionObserver(entries => {
      this.#visible = entries.at(-1)!.isIntersecting;
      this.request();
    });
    const resized = new ResizeObserver(() => this.touch());
    seen.observe(canvas);
    resized.observe(canvas);
    views.add(this);
    this.#cleanUp.push(
      () => seen.disconnect(),
      () => resized.disconnect(),
      () => views.delete(this),
      whenLost(() => {
        this.close();
        options.onlost?.();
      }),
    );
  }

  static async create(canvas: HTMLCanvasElement, options: ViewOptions = {}) {
    return new ModelView(await gpu(), canvas, options);
  }

  close() {
    for (const step of this.#cleanUp.splice(0)) step();
    cancelAnimationFrame(this.#frame);
    this.#use(null, null);
    this.#targets?.destroy();
    this.#targets = null;
  }

  show(model: GpuModel, looks: Look[]) {
    this.#use(model, null);
    this.#mappedCut = "";
    this.paint(looks);
  }

  /** Marks what's different from another version, or stops doing that. */
  compare(other: GpuModel | null) {
    this.#use(this.#model, other);
    this.touch();
  }

  #use(model: GpuModel | null, other: GpuModel | null) {
    for (const m of [model, other]) if (m) m.users++;
    for (const m of [this.#model, this.#other]) if (m) m.users--;
    this.#model = model;
    this.#other = other;
  }

  paint(looks: Look[]) {
    this.#palette = paletteOf(looks);
    this.touch();
  }

  turn(yaw: number, pitch: number) {
    this.yaw += yaw;
    this.pitch = clamp(this.pitch + pitch, PITCH);
    this.touch();
  }

  zoomTo(zoom: number) {
    this.zoom = clamp(zoom, ZOOM);
    this.touch();
  }

  /** Something changed, so start over with a quick frame. */
  touch() {
    this.#moved = true;
    this.request();
  }

  /** Asks for a frame, if there's anything left to draw. */
  request() {
    const behindDialog = !!this.#options.onDesk && !!dialog.element?.matches(":modal");
    if (this.#frame || !this.#model || !this.#visible || document.hidden || behindDialog) return;
    if (!this.#moved && this.#samples >= SAMPLES) return;
    this.#frame = requestAnimationFrame(now => {
      this.#frame = 0;
      this.#draw(now);
    });
  }

  #connect() {
    const context = this.#canvas.getContext("webgpu");
    if (!context) throw new Error("The canvas can't be drawn on");
    const { device, canvasFormat } = this.#gpu;
    const { onDesk } = this.#options;
    if (!onDesk && matchMedia("(dynamic-range: high)").matches) {
      try {
        context.configure({ device, format: "rgba16float", alphaMode: "opaque", toneMapping: { mode: "extended" } });
        this.#hdr = context.getConfiguration()?.toneMapping?.mode === "extended";
      } catch {
        // No bright highlights, then
      }
    }
    if (!this.#hdr) context.configure({ device, format: canvasFormat, alphaMode: onDesk ? "premultiplied" : "opaque" });
    return context;
  }

  /** Makes everything the right size. Nothing when the canvas isn't on the page. */
  #prepare(): Targets | null {
    const canvas = this.#canvas;
    if (!canvas.clientWidth) return null;
    this.#context ??= this.#connect();
    const density = Math.min(devicePixelRatio || 1, this.#options.maxDensity ?? 2);
    const width = clamp(Math.round(canvas.clientWidth * density), { min: 1, max: 2200 });
    const height = clamp(Math.round(canvas.clientHeight * density), { min: 1, max: 1600 });
    if (this.#targets?.width === width && this.#targets.height === height) return this.#targets;

    this.#targets?.destroy();
    canvas.width = width;
    canvas.height = height;
    this.#mappedCut = "";
    this.#moved = true;
    return (this.#targets = createTargets(this.#gpu, width, height, this.#options.onDesk ? 1024 : 2048, this.#hdr));
  }

  /** Where to look from: close enough to fill the view from any side, but steady while turning. */
  #camera(size: Vec3, radius: number, aspect: number) {
    const fov = this.#options.fov ?? 0.5;
    const target: Vec3 = [0, 0, size[2] * 0.47];
    const back: Vec3 = [
      Math.sin(this.yaw) * Math.cos(this.pitch),
      -Math.cos(this.yaw) * Math.cos(this.pitch),
      Math.sin(this.pitch),
    ];
    const right: Vec3 = [Math.cos(this.yaw), Math.sin(this.yaw), 0];
    const up = cross(back, right);
    let fitting = 0;
    for (const x of [-0.5, 0.5])
      for (const y of [-0.5, 0.5])
        for (const z of [0, 1]) {
          const corner: Vec3 = [x * size[0], y * size[1], z * size[2] - target[2]];
          const reach = Math.max(Math.abs(dot(corner, right)) / aspect, Math.abs(dot(corner, up)));
          fitting = Math.max(fitting, reach / Math.tan(fov / 2) + dot(corner, back));
        }
    const anyAngle = radius / Math.sin(fov / 2) / Math.min(1, aspect) ** 0.6;
    const distance = (fitting * 0.7 + anyAngle * 0.3) * 0.97 * this.zoom * (this.#options.pad ?? 1);
    return { fov, target, distance, eye: along(target, back, distance) };
  }

  /** `sample` is which of the averaged pictures this is, or 0 for a quick frame. */
  #uniforms(model: GpuModel, targets: Targets, sample: number) {
    const other = this.#other;
    const { size, info } = model;
    const { onDesk } = this.#options;
    const bounds: Vec3 = other
      ? [Math.max(size[0], other.size[0]), Math.max(size[1], other.size[1]), Math.max(size[2], other.size[2])]
      : size;
    const radius = Math.hypot(...bounds) / 2;
    const center: Vec3 = [0, 0, bounds[2] / 2];
    const { width, height } = targets;
    const aspect = width / height;
    const { fov, target, distance, eye } = this.#camera(bounds, radius, aspect);

    // Each sample moves the picture by less than a pixel, and the lights a little, which softens edges and shadows
    const shake = (base: number, amount: number) => (sample ? (halton(sample, base) - 0.5) * amount : 0);
    const lamp = normalize([-0.62 + shake(5, 0.9), 0.42 + shake(7, 0.24), 1.15]);
    const around = 2 * Math.PI * halton(sample, 11);
    const rise = 0.06 + 0.94 * halton(sample, 13);
    const out = Math.sqrt(1 - rise * rise);
    const sky: Vec3 = [Math.cos(around) * out, Math.sin(around) * out, rise];
    const lampOn = document.documentElement.dataset.lamp !== "off";
    const lampColor = (lampOn ? [1.72, 1.47, 1.14] : [0.2, 0.22, 0.27]).map(c => c * (onDesk ? 0.8 : 1));
    const skyColor = lampOn ? [0.7, 0.78, 0.9] : [0.42, 0.54, 0.78];

    const isCut = this.#isCut(model);
    const lightRadius = radius * 1.03 + 1;
    const near = Math.max(0.5, distance - radius * 3);
    const far = distance + radius * 22;
    const uniforms = new Float32Array(UNIFORM.length);
    uniforms.set(
      multiply(perspective(fov, aspect, near, far, [shake(2, 2 / width), shake(3, 2 / height)]), lookAt(eye, target)),
      UNIFORM.view,
    );
    uniforms.set(lightView(lamp, center, lightRadius), UNIFORM.lamp);
    uniforms.set(lightView(sky, center, lightRadius), UNIFORM.sky);
    uniforms.set(
      [
        ...eye,
        sample,
        ...lamp,
        0,
        ...sky,
        0,
        ...lampColor,
        1,
        ...skyColor,
        1,
        isCut ? this.cut : UNCUT,
        size[2],
        info.layerHeight,
        Number(isCut),
        info.walls,
        info.infill,
        Number(info.pattern.includes("gyroid")),
        Number(info.vase),
        Number(sample > 0),
        Number(!!onDesk),
        Number(!!other),
        this.glow,
        (this.nozzle[0] * size[0]) / 2,
        (this.nozzle[1] * size[1]) / 2,
        radius,
        (2 * distance * Math.tan(fov / 2)) / height,
        0,
        0,
        this.#cutMapSize(model),
        0,
      ],
      UNIFORM.scene,
    );
    uniforms.set(this.#palette, UNIFORM.palette);
    return uniforms;
  }

  #isCut = (model: GpuModel) => this.cut < model.size[2] - 1e-3;
  #cutMapSize = (model: GpuModel) => Math.max(model.size[0], model.size[1]) + 4;

  #coast() {
    if (this.held || Math.abs(this.spin.yaw) + Math.abs(this.spin.pitch) <= 0.0004) return;
    this.yaw += this.spin.yaw;
    this.pitch = clamp(this.pitch + this.spin.pitch, PITCH);
    this.spin.yaw *= 0.93;
    this.spin.pitch *= 0.9;
    this.#moved = true;
  }

  #draw(now: number) {
    const model = this.#model;
    const targets = this.#prepare();
    if (!model || !targets) return;
    const elapsed = Math.min(50, now - (this.#lastFrame || now));
    this.#lastFrame = now;
    const ticking = !!this.#options.tick?.(now, elapsed);
    if (this.#model !== model) return; // closed by the tick
    this.#coast();

    const still = !this.#moved && !ticking;
    this.#samples = still ? this.#samples + 1 : 0;
    this.#moved = false;

    const { device, pipelines } = this.#gpu;
    const { groups } = targets;
    device.queue.writeBuffer(targets.uniforms, 0, this.#uniforms(model, targets, this.#samples));
    const encoder = device.createCommandEncoder();
    const drawMesh = (pass: GPURenderPassEncoder, mesh: GpuModel, withNormals = false) => {
      pass.setVertexBuffer(0, mesh.positions);
      if (withNormals) pass.setVertexBuffer(1, mesh.normals);
      pass.setIndexBuffer(mesh.indices, "uint32");
      pass.drawIndexed(mesh.count);
    };
    const render = (
      pipeline: GPURenderPipeline,
      colorAttachments: GPURenderPassColorAttachment[],
      depth: GPUTexture | null,
      draw: (pass: GPURenderPassEncoder) => void,
    ) => {
      const pass = encoder.beginRenderPass({
        colorAttachments,
        ...(depth && { depthStencilAttachment: clearedDepth(depth) }),
      });
      pass.setPipeline(pipeline);
      if (depth) pass.setBindGroup(0, groups.scene);
      draw(pass);
      pass.end();
    };

    const cut = this.#isCut(model) ? `${model.key} ${this.cut}` : "";
    if (cut && cut !== this.#mappedCut) {
      this.#mappedCut = cut;
      render(pipelines.cutMap, [colorTarget(targets.cutMap)], targets.cutDepth, pass => drawMesh(pass, model));
      this.#measureCut(encoder, targets, model);
    }
    render(pipelines.lamp, [], targets.lamp, pass => drawMesh(pass, model));
    if (still) render(pipelines.sky, [], targets.sky, pass => drawMesh(pass, model));
    const other = this.#other;
    if (other)
      render(pipelines.ghost, [colorTarget(targets.ghost)], targets.depth, pass => drawMesh(pass, other, true));
    render(pipelines.mesh, [colorTarget(still ? targets.sample : targets.moving)], targets.depth, pass => {
      pass.setBindGroup(1, groups.maps);
      drawMesh(pass, model, true);
      pass.setPipeline(pipelines.mat);
      pass.draw(4);
    });
    if (still) {
      render(
        pipelines.accumulate,
        [colorTarget(targets.average, this.#samples === 1 ? "clear" : "load")],
        null,
        pass => {
          const share = 1 / this.#samples;
          pass.setBindGroup(0, groups.accumulate);
          pass.setBlendConstant([share, share, share, share]);
          pass.draw(3);
        },
      );
    }

    // Fade from the quick frame to the average once that has enough samples to look better
    const progress = clamp((this.#samples - 3) / 22, { min: 0, max: 1 });
    device.queue.writeBuffer(
      targets.show,
      0,
      new Float32Array([
        progress * progress * (3 - 2 * progress),
        this.#hdr ? 2.2 : 1.02,
        Number(!!this.#options.onDesk),
        0,
      ]),
    );
    render(targets.showPipeline, [colorTarget(this.#context!.getCurrentTexture())], null, pass => {
      pass.setBindGroup(0, groups.show);
      pass.draw(3);
    });
    device.queue.submit([encoder.finish()]);
    if (!this.#shown) {
      this.#shown = true;
      this.#options.onshown?.();
    }

    if (ticking || this.#samples < SAMPLES) this.request();
    else this.#options.onsettled?.();
  }

  /** Works out how far every spot on the cut is from a wall. */
  #measureCut(encoder: GPUCommandEncoder, targets: Targets, model: GpuModel) {
    const { device, pipelines } = this.#gpu;
    const { groups } = targets;
    device.queue.writeBuffer(targets.measure, 0, new Float32Array([0, 0, this.#cutMapSize(model) / CUT_MAP, 0]));
    const pass = encoder.beginComputePass();
    const run = (pipeline: GPUComputePipeline, bindGroup: GPUBindGroup) => {
      pass.setPipeline(pipeline);
      pass.setBindGroup(0, bindGroup);
      pass.dispatchWorkgroups(CUT_MAP / 8, CUT_MAP / 8);
    };
    run(pipelines.seed, groups.seed);
    for (const step of groups.steps) run(pipelines.step, step);
    run(pipelines.measure, groups.measure);
    pass.end();
  }
}
