// The light around a spool that prints on with nothing left: a golden glow and beams that turn slowly, drawn by a shader.

const VERTEX = `#version 300 es
void main() {
  gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 4. - 1., 0, 1);
}`;
const FRAGMENT = `#version 300 es
precision highp float;
uniform vec2 size;    // of the canvas, in CSS pixels
uniform vec2 middle;  // of the spool, from the bottom left
uniform vec2 box;     // half the spool's size
uniform float corner;
uniform float reach;  // how far the light goes
uniform float halo;   // 1 with a ring around the spool, which also fades the light at the canvas's edges
uniform float scale;
uniform float time;
out vec4 color;

float hash(vec2 p) { return fract(sin(dot(p, vec2(41.3, 289.1))) * 43758.5); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3. - 2. * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}

void main() {
  vec2 at = gl_FragCoord.xy / scale, p = at - middle;
  vec2 q = abs(p) - box + corner;
  float d = length(max(q, 0.)) + min(max(q.x, q.y), 0.) - corner; // from the spool's edge
  float off = max(d, 0.), a = atan(p.y, p.x);
  // Two layers of beams that turn against each other
  vec2 one = vec2(cos(a + time * .13), sin(a + time * .13)), two = vec2(cos(a - time * .08), sin(a - time * .08));
  float beams = smoothstep(.42, .88, noise(one * 4.2 + 20.)) * .75 + smoothstep(.45, .9, noise(two * 8.5 + 50.)) * .5;
  float glow = exp(-off / (reach * .16)) * mix(.8, .5, halo) + exp(-off / (reach * .5)) * .22;
  float rays = beams * exp(-off / (reach * .55)) * mix(.85, .6, halo);
  float ring = halo * exp(-pow((d - 8.) / 1.1, 2.)) * .8;
  float light = clamp((glow + rays) * (.92 + .08 * sin(time * 1.7)) + ring, 0., 1.);
  vec2 edge = min(at, size - at);
  light *= mix(1., smoothstep(0., reach * .7, min(edge.x, edge.y)), halo);
  vec3 gold = mix(vec3(1., .74, .24), vec3(1., .97, .84), smoothstep(.35, 1., light));
  color = vec4(gold * light, light);
}`;

/** The spool's place in the canvas, in CSS pixels from the top left. */
export interface Place {
  x: number;
  y: number;
  width: number;
  height: number;
  corner: number;
}

/** Returns what draws it at a moment, in seconds, or null without WebGL. */
export function auraOn(canvas: HTMLCanvasElement, place: Place, reach: number, halo: boolean) {
  const gl = canvas.getContext("webgl2", { antialias: false, depth: false, powerPreference: "low-power" });
  if (!gl) return null;
  const { clientWidth: width, clientHeight: height } = canvas;
  const scale = Math.min(2, devicePixelRatio || 1);
  canvas.width = Math.round(width * scale);
  canvas.height = Math.round(height * scale);
  const program = gl.createProgram();
  for (const [type, source] of [
    [gl.VERTEX_SHADER, VERTEX],
    [gl.FRAGMENT_SHADER, FRAGMENT],
  ] as const) {
    const shader = gl.createShader(type)!;
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    gl.attachShader(program, shader);
  }
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
    if (!gl.isContextLost()) console.warn("Aura:", gl.getProgramInfoLog(program));
    return null;
  }
  gl.useProgram(program);
  gl.viewport(0, 0, canvas.width, canvas.height);
  const at = (name: string) => gl.getUniformLocation(program, name);
  gl.uniform2f(at("size"), width, height);
  gl.uniform2f(at("middle"), place.x, height - place.y);
  gl.uniform2f(at("box"), place.width / 2, place.height / 2);
  gl.uniform1f(at("corner"), place.corner);
  gl.uniform1f(at("reach"), reach);
  gl.uniform1f(at("halo"), halo ? 1 : 0);
  gl.uniform1f(at("scale"), scale);
  const time = at("time");
  return (seconds: number) => {
    gl.uniform1f(time, seconds);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  };
}
