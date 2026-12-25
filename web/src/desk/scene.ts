// The desk: one WebGL picture, redrawn only when the light or the size changes.
// The mat's printing is drawn as ink, the wood and mat are generated, and both are lit by the lamp.
import { reducedMotion } from "../lib/browser";
import { dialog } from "../lib/dialog.svelte";
import { GRAIN, LIGHT, VERTEX } from "./desk-shaders";
import { isNarrow, lamp, lampOver } from "./lamp.svelte";
import { matOn, printMat, type Rect } from "./mat";
import { Shadows } from "./shadows";

const FADE = 420;
const UNIFORMS = ["R", "D", "lit", "K", "M", "L", "V", "T", "B"] as const;

interface Program {
  program: WebGLProgram;
  at: Record<(typeof UNIFORMS)[number], WebGLUniformLocation | null>;
}
interface Renderer {
  gl: WebGL2RenderingContext;
  grain: Program;
  light: Program;
  ink: WebGLTexture;
  bumps: WebGLTexture;
  frame: WebGLFramebuffer;
}

function startWebGl(canvas: HTMLCanvasElement): Renderer | null {
  const gl = canvas.getContext("webgl2", { antialias: false, alpha: false, powerPreference: "low-power" });
  if (!gl) return null;

  const compile = (type: number, source: string) => {
    const shader = gl.createShader(type)!;
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS))
      throw new Error(gl.getShaderInfoLog(shader) ?? "The shader didn't compile");
    return shader;
  };
  const link = (fragment: string): Program => {
    const program = gl.createProgram();
    gl.attachShader(program, compile(gl.VERTEX_SHADER, VERTEX));
    gl.attachShader(program, compile(gl.FRAGMENT_SHADER, fragment));
    gl.bindAttribLocation(program, 0, "corner");
    gl.linkProgram(program);
    return {
      program,
      at: Object.fromEntries(UNIFORMS.map(name => [name, gl.getUniformLocation(program, name)])) as Program["at"],
    };
  };
  const texture = (unit: number, filter: number) => {
    const created = gl.createTexture();
    gl.activeTexture(unit);
    gl.bindTexture(gl.TEXTURE_2D, created);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, filter);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, filter);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    return created;
  };

  // One triangle that covers everything
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  return {
    gl,
    grain: link(GRAIN),
    light: link(LIGHT),
    ink: texture(gl.TEXTURE0, gl.LINEAR),
    bumps: texture(gl.TEXTURE1, gl.NEAREST),
    frame: gl.createFramebuffer(),
  };
}

export class Scene {
  #desk: HTMLElement;
  #canvas: HTMLCanvasElement;
  #renderer: Renderer | null = null;
  #width = 0;
  #height = 0;
  #density = 1;
  #mat: Rect = { x: 0, y: 0, width: 0, height: 0 };
  /** How far the lamp is on, from 0 to 1. */
  #lit = lamp.on ? 1 : 0;
  #lean: [number, number] = [0, 0];
  #shadows = new Shadows();
  #frame = 0;
  #visible = true;
  #cleanUp: (() => void)[] = [];

  constructor(desk: HTMLElement, canvas: HTMLCanvasElement) {
    this.#desk = desk;
    this.#canvas = canvas;
    this.#start();

    const listen = (type: string, listener: (e: Event) => void) => {
      canvas.addEventListener(type, listener);
      this.#cleanUp.push(() => canvas.removeEventListener(type, listener));
    };
    listen("webglcontextlost", e => {
      e.preventDefault(); // or it won't be restored
      this.#renderer = null;
      desk.classList.add("nogl");
    });
    listen("webglcontextrestored", () => {
      this.#start();
      this.#resize(true);
    });

    const seen = new IntersectionObserver(entries => (this.#visible = entries.at(-1)!.isIntersecting));
    const resized = new ResizeObserver(() => this.#resize());
    const changed = new MutationObserver(() => this.redraw()); // something new needs a shadow
    seen.observe(desk);
    resized.observe(desk);
    changed.observe(desk.querySelector(".wrap")!, { childList: true, subtree: true });
    changed.observe(document.documentElement, { attributeFilter: ["data-pose"] });
    this.#cleanUp.push(
      () => seen.disconnect(),
      () => resized.disconnect(),
      () => changed.disconnect(),
    );
    document.fonts?.ready.then(() => this.#resize(true)); // the mat has numbers on it
  }

  destroy() {
    for (const step of this.#cleanUp) step();
    cancelAnimationFrame(this.#frame);
  }

  redraw = () => {
    this.#frame ||= requestAnimationFrame(() => this.#draw());
  };

  /** Fades to whether the lamp is on. */
  switchLamp(on: boolean) {
    const from = this.#lit;
    const to = on ? 1 : 0;
    if (from === to) return;
    if (reducedMotion.matches) {
      this.#lit = to;
      return this.redraw();
    }
    const start = performance.now();
    const step = (now: number) => {
      if (lamp.on !== on) return; // switched back already
      const t = Math.max(0, Math.min(1, (now - start) / FADE));
      this.#lit = from + (to - from) * t * t * (3 - 2 * t);
      this.#draw();
      if (t < 1) requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
  }

  /** Slides the reflections, turns the shine on the rolls and swings the shadows. The lamp itself stays where it is. */
  tilt(x: number, y: number) {
    this.#lean = [x, y];
    // The rolls are down the page, so theirs turn even with the desk out of sight
    const turn = Math.round(x * 30 + y * 12) + "deg";
    for (const roll of document.querySelectorAll<HTMLElement>(".spool")) roll.style.setProperty("--lean", turn);
    if (!this.#visible || dialog.element?.matches(":modal")) return;
    this.#shadows.draw(this.#lean, false);
    this.#light();
  }

  #start() {
    try {
      this.#renderer = startWebGl(this.#canvas);
    } catch (e) {
      console.warn("Desk:", e);
    }
    this.#desk.classList.toggle("nogl", !this.#renderer); // the stylesheet has a plain one
  }

  /** The height of the phone's status bar. */
  get #top() {
    return this.#desk.querySelector<HTMLElement>(".lamp")?.offsetTop ?? 0;
  }

  #resize(force = false) {
    const { width, height, top } = this.#desk.getBoundingClientRect();
    if (!width) return;
    if (!force && Math.abs(width - this.#width) < 0.5 && Math.abs(height - this.#height) < 0.5) return this.redraw();
    this.#width = width;
    this.#height = height;
    this.#density = Math.min(2, devicePixelRatio || 1);
    this.#mat = matOn(width, height, this.#top);
    if (this.#renderer) {
      this.#canvas.width = Math.round(width * this.#density);
      this.#canvas.height = Math.round(height * this.#density);
      const printed = document.createElement("canvas");
      printMat(
        printed,
        width,
        height,
        this.#density,
        this.#mat,
        this.#desk.querySelector("#ttl")!.getBoundingClientRect().bottom - top,
      );
      this.#bake(this.#renderer, printed);
    }
    this.#draw();
  }

  /** Draws everything that doesn't depend on the light. */
  #bake({ gl, grain, ink, bumps, frame }: Renderer, printed: HTMLCanvasElement) {
    const { width, height } = this.#canvas;
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, bumps);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, width, height, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, ink);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, printed);

    gl.bindFramebuffer(gl.FRAMEBUFFER, frame);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, bumps, 0);
    this.#fill(gl, grain);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  }

  #draw() {
    cancelAnimationFrame(this.#frame);
    this.#frame = 0;
    if (!this.#width) return;
    const { center, y } = lampOver(this.#width, lamp.position);
    this.#shadows.measure(this.#desk, center, this.#top + y);
    this.#shadows.draw(this.#lean, true);
    this.#light();
  }

  #light() {
    if (!this.#renderer) return;
    const { gl, light } = this.#renderer;
    const [leanX, leanY] = this.#lean;
    const { left, right, width, y } = lampOver(this.#width, lamp.position);
    const slide = leanX * this.#width * 0.1;
    gl.useProgram(light.program);
    gl.uniform2f(light.at.V, leanX, leanY);
    gl.uniform1i(light.at.T, 0);
    gl.uniform1i(light.at.B, 1);
    gl.uniform1f(light.at.lit, this.#lit);
    gl.uniform1f(light.at.K, isNarrow(this.#width) ? 0.5 : 1);
    gl.uniform3f(light.at.L, left + width * 0.05 - slide, right - width * 0.05 - slide, y + this.#top - leanY * 46);
    this.#fill(gl, light);
  }

  #fill(gl: WebGL2RenderingContext, { program, at }: Program) {
    const { x, y, width, height } = this.#mat;
    gl.useProgram(program);
    gl.viewport(0, 0, this.#canvas.width, this.#canvas.height);
    gl.uniform2f(at.R, this.#width, this.#height);
    gl.uniform1f(at.D, this.#density);
    gl.uniform4f(at.M, x, y, width, height);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
}
