// The drawers' fronts are thick clear plastic with rounded edges, which bend what's behind them. Red, green and blue
// bend by different amounts, so edges get colored fringes. Browsers can't all do that to a page, but what's behind a
// front is known: the drawer, and a model that may be on its way up. So this shader looks at those through the front,
// wherever it is. One WebGL canvas draws every front, and each keeps a copy, so only drawers that move cost anything.

const SAMPLES = 12;
const VERTEX = `#version 300 es
void main() {
  gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 4. - 1., 0, 1);
}`;
const FRAGMENT = `#version 300 es
precision highp float;
uniform vec2 size;     // of the front, in CSS pixels
uniform float scale;
uniform mat3 place;    // from a point on the front to the one it covers in the drawer
uniform vec4 model;    // its middle, and half its size
uniform float open;    // 0 to 1
uniform bool dark;
uniform sampler2D picture;
out vec4 color;

const float BEZEL = 21.; // how far in from the edge the plastic curves
const float BEND = 28.;  // how far the very edge bends the view
const float BULGE = .04; // the flat part bends a little too, more toward the sides

const float BLUR = .7;   // the plastic is a little cloudy: a Gaussian blur's sigma

/** How far outside a box with the drawer's corners a point is. */
float outside(vec2 p, vec2 half_) {
  float r = p.y < 0. ? 7. : 13.;
  vec2 q = abs(p) - half_ + r;
  return length(max(q, 0.)) + min(max(q.x, q.y), 0.) - r;
}

vec4 over(vec4 top, vec4 under) { return top + under * (1. - top.a); }

vec4 modelAt(vec2 p) {
  vec2 at = (p - model.xy) / model.zw * .5 + .5;
  vec2 on = step(abs(at - .5), vec2(.5));
  return texture(picture, at) * on.x * on.y;
}

/** What's at a point in the drawer. The blur looks around it, each time at another angle. */
vec4 drawer(vec2 p, float turn) {
  float reach = length((p - vec2(size.x * .5, 0)) / (size * vec2(.9, 1.1)));
  vec3 back = dark ? mix(vec3(.525, .584, .671), vec3(.227, .275, .349), min(reach, 1.))
                   : mix(vec3(.984, .988, .992), vec3(.725, .761, .804), min(reach, 1.));
  back *= 1. - .3 * exp(-max(p.y, 0.) / 7.);                  // the shadow under the top edge
  float wall = abs(outside(p - size * .5, size * .5 - 16.)); // where the walls meet the back
  back = mix(back, dark ? vec3(.04, .06, .1) : vec3(.23, .29, .37), (dark ? .4 : .22) * smoothstep(2.2, .4, wall));
  vec4 seen = vec4(back, 1);
  if (model.z > 0.) {
    vec2 low = (p - vec2(0, 6) - model.xy) / model.zw * .5 + .5;
    vec2 on = step(abs(low - .5), vec2(.5));
    seen.rgb *= 1. - .45 * textureLod(picture, low, 4.).a * on.x * on.y;
    // Pairs of rings: together they spread as far as the Gaussian does
    vec2 near = vec2(cos(turn), sin(turn)) * BLUR * .9;
    vec2 far = vec2(near.x - near.y, near.x + near.y) * 1.68;
    vec4 print = .17 * (modelAt(p + near) + modelAt(p - near) + modelAt(p + near.yx * vec2(-1, 1)) + modelAt(p + near.yx * vec2(1, -1)))
               + .08 * (modelAt(p + far) + modelAt(p - far) + modelAt(p + far.yx * vec2(-1, 1)) + modelAt(p + far.yx * vec2(1, -1)));
    print.rgb *= .95;
    seen = over(print, seen);
  }
  return seen * smoothstep(.6, -.6, outside(p - size * .5, size * .5));
}

void main() {
  vec2 p = vec2(gl_FragCoord.x, size.y * scale - gl_FragCoord.y) / scale;
  vec2 mid = p - size * .5;
  float edge = outside(mid, size * .5);
  vec2 step_ = vec2(.5, 0);
  vec2 normal = vec2(outside(mid + step_, size * .5) - outside(mid - step_, size * .5),
                     outside(mid + step_.yx, size * .5) - outside(mid - step_.yx, size * .5));
  normal /= max(length(normal), .001);
  float t = clamp(1. + edge / BEZEL, 0., 1.);
  vec2 unit = mid / (size * .5);
  vec2 bend = normal * (1. - sqrt(1. - t * t)) * BEND + mid * BULGE * dot(unit, unit);

  vec3 light = vec3(0), share = vec3(0);
  float solid = 0.;
  for (int i = 0; i < ${SAMPLES}; i++) {
    float hue = (float(i) + .5) / ${SAMPLES}.;                              // from red to blue
    vec3 part = max(1. - abs(hue - vec3(.1, .5, .9)) * 2.4, 0.);
    vec3 through = place * vec3(p - bend * mix(.6, 1.45, hue), 1);
    vec4 seen = drawer(through.xy / through.z, float(i) * 2.4);
    light += seen.rgb * part;
    share += part;
    solid += seen.a / ${SAMPLES}.;
  }
  color = vec4(light / share, solid);

  // Light on the plastic itself: a sheen, a streak that moves as it tilts, and a bright rim
  float sheen = mix(.26, .06, smoothstep(0., 14., p.y)) + .22 * smoothstep(.55, 1., p.y / size.y);
  float across = (p.x + p.y * .55) / size.x - mix(.22, .92, open);
  sheen += .1 * exp(-across * across * 90.) + .07 * exp(-pow(across - .13, 2.) * 900.);
  float facing = abs(dot(normal, normalize(vec2(-.5, -.86))));
  sheen += mix(.25, .85, facing * facing) * smoothstep(-2., -.6, edge);
  sheen *= dark ? .42 : 1.;
  color = over(vec4(min(sheen, 1.)), color);
}`;

export interface Front {
  width: number;
  height: number;
  /** Where the front is now. */
  place: DOMMatrix;
  /** The model behind it, with its middle and half its size. */
  model: { image: HTMLImageElement; at: [x: number, y: number, w: number, h: number] } | null;
  /** 0 to 1. */
  open: number;
  dark: boolean;
}

/** Where the front is in the drawer, as CSS puts it: turned around its bottom edge, and seen from the middle. */
export function placeOf(transform: string, width: number, height: number) {
  const seen = new DOMMatrix();
  seen.m34 = -1 / 900; // .dw's perspective
  return new DOMMatrix()
    .translate(width / 2, height / 2)
    .multiply(seen)
    .translate(0, height / 2)
    .multiply(new DOMMatrix(transform === "none" ? "" : transform))
    .translate(-width / 2, -height);
}

function start() {
  const canvas = document.createElement("canvas");
  const gl = canvas.getContext("webgl2", { antialias: false, depth: false, powerPreference: "low-power" });
  if (!gl) return null;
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
    if (!gl.isContextLost()) console.error("Drawer glass:", gl.getProgramInfoLog(program));
    return null;
  }
  gl.useProgram(program);
  gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
  canvas.addEventListener("webglcontextlost", () => (studio = undefined)); // the next front starts another
  const at = (name: string) => gl.getUniformLocation(program, name);
  const places = {
    size: at("size"),
    scale: at("scale"),
    place: at("place"),
    model: at("model"),
    open: at("open"),
    dark: at("dark"),
  };
  return { canvas, gl, places, pictures: new Map<HTMLImageElement, WebGLTexture>() };
}
/** Null if this browser can't; the fronts stay plain then. */
let studio: ReturnType<typeof start> | undefined;

const KEEP = 40; // pictures on the graphics card

function usePicture({ gl, pictures }: NonNullable<typeof studio>, image: HTMLImageElement) {
  let picture = pictures.get(image);
  if (picture) {
    gl.bindTexture(gl.TEXTURE_2D, picture);
    pictures.delete(image); // and back in as the newest
  } else {
    picture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, picture);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, image);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    const [oldest] = pictures;
    if (pictures.size >= KEEP) {
      gl.deleteTexture(oldest[1]);
      pictures.delete(oldest[0]);
    }
  }
  pictures.set(image, picture);
}

/** Draws a front as it is now. False if this browser can't. */
export function drawFront(target: HTMLCanvasElement, { width, height, place, model, open, dark }: Front) {
  studio ??= studio === null ? null : start();
  if (!studio) return false;
  const { canvas, gl, places } = studio;
  const scale = Math.min(2, devicePixelRatio || 1);
  const across = Math.round(width * scale);
  const down = Math.round(height * scale);
  if (canvas.width !== across || canvas.height !== down) {
    canvas.width = across;
    canvas.height = down;
  }
  if (target.width !== across || target.height !== down) {
    target.width = across;
    target.height = down;
  }
  gl.viewport(0, 0, across, down);
  gl.uniform2f(places.size, width, height);
  gl.uniform1f(places.scale, scale);
  const m = place;
  gl.uniformMatrix3fv(places.place, false, [m.m11, m.m12, m.m14, m.m21, m.m22, m.m24, m.m41, m.m42, m.m44]);
  gl.uniform4f(places.model, ...(model?.at ?? ([0, 0, 0, 0] as const)));
  gl.uniform1f(places.open, open);
  gl.uniform1i(places.dark, Number(dark));
  if (model) usePicture(studio, model.image);
  gl.drawArrays(gl.TRIANGLES, 0, 3);
  const copy = target.getContext("2d")!;
  copy.clearRect(0, 0, across, down);
  copy.drawImage(canvas, 0, 0);
  return true;
}

// The ones that aren't moving are drawn a few at a time, so the page never waits for all of them
const queue = new Set<() => void>();
let working = false;
export function soon(job: () => void) {
  queue.add(job);
  if (!working) requestAnimationFrame(work);
  working = true;
}
export const never = (job: () => void) => queue.delete(job);
function work() {
  for (const job of [...queue].slice(0, 3)) {
    queue.delete(job);
    job();
  }
  working = queue.size > 0;
  if (working) requestAnimationFrame(work);
}
