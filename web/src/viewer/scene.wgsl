// Draws a model: a quick lit frame while something moves, then many samples with the lamp and the room's light moved
// a little each time, averaged into a soft final image. view.ts decides which of the two happens.
//
// Entry points: vs + fs the model, vs + fsGhost the version it's compared with, vsLamp and vsSky + fsShadow the
// shadow maps, vsMap + fsMap the layer at the cut, vsMat + fsMat the cutting mat, vsFull + fsCopy and fsShow the screen.

struct U {
  vp:mat4x4f,
  lamp:mat4x4f,
  sky:mat4x4f,
  eye:vec4f,
  ldir:vec4f,
  sdir:vec4f,
  lcol:vec4f,
  scol:vec4f,
  cut:vec4f, // z of the cut, model height, layer height, 1 = cut is open
  wall:vec4f, // loops, infill density, pattern (1 = gyroid), 1 = vase
  mode:vec4f, // 1 = averaging, 1 = on the desk (no mat), 1 = comparing, glow
  hot:vec4f, // nozzle x, y, radius of the scene, millimeters per pixel at the target
  map:vec4f, // cut map: center x, y, size in mm
  pal:array<vec4f,16>,
  pal2:array<vec4f,16>,
};
@group(0) @binding(0) var<uniform> u:U;
@group(1) @binding(0) var lampT:texture_depth_2d;
@group(1) @binding(1) var skyT:texture_depth_2d;
@group(1) @binding(2) var cmp:sampler_comparison;
@group(1) @binding(3) var ghostT:texture_2d<f32>;
@group(1) @binding(4) var<storage,read> sdf:array<f32>;
const MAPN = 1024;

struct V {
  @builtin(position) p:vec4f,
  @location(0) w:vec3f,
  @location(1) n:vec3f,
  @location(2) @interpolate(flat) m:u32,
};
@vertex fn vs(@location(0) a:vec4f, @location(1) n:vec4f) -> V {
  return V(u.vp * vec4f(a.xyz, 1), a.xyz, n.xyz, u32(a.w));
}

// shadow maps
struct S {
  @builtin(position) p:vec4f,
  @location(0) z:f32,
  @location(1) @interpolate(flat) m:u32,
};
fn through(p:vec2f, m:u32, share:f32) -> bool {
  return u.mode.x > 0 && u.pal[m].w == 3 && hash(p + vec2f(u.eye.w * 13.7, u.eye.w * 7.3)) < share;
}

@vertex fn vsLamp(@location(0) a:vec4f) -> S {
  return S(u.lamp * vec4f(a.xyz, 1), a.z, u32(a.w));
}

@vertex fn vsSky(@location(0) a:vec4f) -> S {
  return S(u.sky * vec4f(a.xyz, 1), a.z, u32(a.w));
}

@fragment fn fsShadow(s:S) {
  if (s.z > u.cut.x || through(s.p.xy, s.m, .62)) {
    discard;
  }
}

// looking straight down from the cut: a back face means the point is inside the part
@vertex fn vsMap(@location(0) a:vec4f) -> @builtin(position) vec4f {
  return vec4f((a.xy - u.map.xy) / u.map.z * 2, (u.cut.x - a.z) / (u.cut.y + 1), 1);
}

@fragment fn fsMap(@builtin(front_facing) f:bool) -> @location(0) vec4f {
  return vec4f(select(1.0, 0.0, f), 0, 0, 1);
}

fn lit(t:texture_depth_2d, m:mat4x4f, w:vec3f, soft:f32) -> f32 {
  let q = m * vec4f(w, 1);
  let c = vec3f(q.x * .5 + .5, .5 - q.y * .5, min(q.z, 1));
  let px = 1 / f32(textureDimensions(t).x);
  if (soft == 0) {
    return textureSampleCompareLevel(t, cmp, c.xy, c.z);
  }
  var s = 0.0;
  for (var i = -2; i <= 2; i++) {
    for (var j = -2; j <= 2; j++) {
      s += textureSampleCompareLevel(t, cmp, c.xy + vec2f(f32(i), f32(j)) * px * soft, c.z);
    }
  }
  return s / 25;
}

// the room, as something shiny would see it: lamp bar overhead, window to the left
fn room(r:vec3f, rough:f32) -> vec3f {
  let k = .03 + rough * rough * 1.5;
  let up = smoothstep(-.35, .9, r.z);
  var c = mix(vec3f(.035), u.scol.rgb * .62, up);
  let L = normalize(u.ldir.xyz);
  let d = r - L * dot(r, L);
  let along = r.x - L.x;
  let across = length(vec3f(0, d.y, d.z));
  c += u.lcol.rgb * .62 * exp(-across * across / k) * exp(-max(abs(along) - .55, 0) * max(abs(along) - .55, 0) / k) * step(0, dot(r, L)) / (1 + rough * 5);
  let w = max(dot(r, normalize(vec3f(-1, -.35, .55))), 0);
  return c + u.scol.rgb * .8 * pow(w, 26 / (1 + rough * 10)) / (1 + rough * 3);
}

fn hash(p:vec2f) -> f32 {
  return fract(sin(dot(p, vec2f(127.1, 311.7))) * 43758.5453);
}

fn wallAt(p:vec2f) -> f32 {
  let q = clamp(((p - u.map.xy) / u.map.z + .5) * MAPN - .5, vec2f(0), vec2f(MAPN - 2));
  let i = vec2u(q);
  let f = fract(q);
  let k = (u32(MAPN) - 1 - i.y) * u32(MAPN) + i.x;
  return mix(mix(sdf[k], sdf[k + 1], f.x), mix(sdf[k - u32(MAPN)], sdf[k - u32(MAPN) + 1], f.x), f.y);
}

// a point on the model after the cut: color, roughness, normal, and whether it is on the open face
struct P {
  p:vec3f,
  n:vec3f,
  open:bool,
};
fn hit(i:V, front:bool, flat_n:vec3f) -> P {
  var o:P;
  o.p = i.w;
  o.open = false;
  let v = normalize(u.eye.xyz - i.w);
  if (!front && u.cut.w > 0 && u.eye.z > u.cut.x) {
    let t = (u.cut.x - u.eye.z) / (i.w.z - u.eye.z);
    o.p = u.eye.xyz + (i.w - u.eye.xyz) * t;
    o.n = vec3f(0, 0, 1);
    o.open = true;
    return o;
  }
  var f = flat_n;
  if (dot(f, v) < 0) {
    f = -f;
  }
  let l = length(i.n);
  var s = i.n / max(l, 1e-6);
  if (dot(s, f) < 0) {
    s = -s;
  }
  o.n = select(f, normalize(mix(f, s, smoothstep(.965, .992, dot(s, f)))), l > 1e-6);
  return o;
}

struct Shade {
  c:vec3f,
  a:f32,
};
fn light(p:vec3f, n:vec3f, base:vec3f, rough:f32, spec:f32, v:vec3f, shade:bool) -> vec3f {
  let L = normalize(u.ldir.xyz);
  let nl = max(dot(n, L), 0);
  let q = p + n * u.hot.w * 1.6;
  var sh = 1.0;
  if (shade && nl > 0) {
    sh = lit(lampT, u.lamp, q, select(1.6, 0.0, u.mode.x > 0));
  }
  var amb:vec3f;
  if (u.mode.x > 0) {
    let S = u.sdir.xyz;
    let k = max(dot(n, S), 0);
    var vis = 1.0;
    if (shade && k > 0) {
      vis = lit(skyT, u.sky, q, 0);
    }
    amb = u.scol.rgb * (.55 + .9 * S.z) * 2 * k * vis * .5;
  } else {
    amb = u.scol.rgb * (.26 + .26 * n.z) * mix(.75, 1, smoothstep(0, .25 * u.cut.y, p.z));
  }
  amb += u.lcol.rgb * .045 * max(-n.z, 0) + u.scol.rgb * .05;
  let h = normalize(L + v);
  let a = rough * rough + .05;
  let nh = max(dot(n, h), 0);
  let dd = nh * nh * (a * a - 1) + 1;
  let ggx = min(a * a / (3.1416 * dd * dd), 40);
  let fr = spec + (1 - spec) * pow(clamp(1 - dot(n, v), 0, 1), 5) * (1 - rough * .7);
  let r = reflect(-v, n);
  return base * (u.lcol.rgb * nl * sh + amb) + u.lcol.rgb * ggx * fr * nl * sh * .3 + room(r, rough) * fr * mix(.55, 1, sh);
}

fn plastic(i:V, h:P, v:vec3f, fp:vec3f) -> vec3f {
  let A = u.pal[i.m];
  let B = u.pal2[i.m];
  let kind = A.w;
  var base = A.rgb;
  var rough = .42;
  var spec = .045;
  var n = h.n;
  let p = h.p;
  if (B.w == 1) {
    base = mix(base, B.rgb, smoothstep(-.55, .55, dot(n, normalize(vec3f(.8, -.5, .1)))));
  } // two-color silk: each side of the strand shows one color
  if (B.w == 2) {
    base = mix(base, B.rgb, .5 - .5 * cos(p.z * .12));
  }
  if (kind == 1) {
    rough = .24;
    spec = .34;
  }
  if (kind == 2) {
    rough = .72;
    spec = .03;
  }
  if (kind == 3) {
    rough = .16;
    spec = .06;
  }
  if (kind == 4) {
    rough = .8;
    spec = .025;
  }
  if (h.open) {
    let d = wallAt(p.xy);
    let lw = .42;
    let W = u.wall.x * lw;
    let px = max((fp.x + fp.y) * .6, .001);
    let line = max(lw, px * 1.25);
    var c = base;
    let den = u.wall.y;
    if (d < W) {
      let k = fract(d / lw);
      c *= 1 - .38 * smoothstep(.0, .0 + .22, abs(k - .5) - .28) * clamp(1.4 - px / lw * 2, 0, 1);
    } else if (u.wall.w > 0 || den < .01) {
      c *= .07;
    } else {
      var f = 0.0;
      if (u.wall.z > 0) {
        let s = 2.44 * den / lw * 1.0;
        let q = vec3f(p.xy, u.cut.x) * s * 1.15;
        let g = sin(q.x) * cos(q.y) + sin(q.y) * cos(q.z) + sin(q.z) * cos(q.x);
        let e = max(s * px * 1.1, .001);
        f = 1 - smoothstep(.5 * line * s * 1.5, .5 * line * s * 1.5 + e, abs(g));
        f = mix(f, .3, smoothstep(.9, 1.8, px * s));
      } else {
        let s = 2 * lw / den;
        let q = vec2f(p.x + p.y, p.x - p.y) * .7071 / s;
        let g = abs(fract(q) - .5) * s;
        let e = px * .7;
        f = max(1 - smoothstep(line * .5, line * .5 + e, .5 * s - g.x), 1 - smoothstep(line * .5, line * .5 + e, .5 * s - g.y));
        f = mix(f, .3, smoothstep(.3, .6, px / s));
      }
      c = mix(c * .06, c * .72, clamp(f, 0, 1));
    }
    var o = light(p, n, c, .5, .035, v, false);
    let dh = length(p.xy - u.hot.xy) / max(u.map.z * .16, 4);
    o += u.mode.w * vec3f(1.15, .27, .04) * (exp(-dh * dh * 3) + .04) * select(.25, 1.0, d < W);
    return o;
  }
  // the lines that every layer leaves, at this file's real layer height
  let side = sqrt(max(1 - n.z * n.z, 0));
  let q = p.z / u.cut.z;
  let fw = fp.z / u.cut.z;
  let see = 1 - smoothstep(.22, .62, fw);
  let w = fract(q) - .5;
  n = normalize(n + vec3f(0, 0, w * 1.15 * side * see));
  base *= 1 - .3 * see * side * smoothstep(.3, .5, abs(w));
  rough = mix(rough, min(rough + .12, 1), side * (1 - see));
  if (abs(h.n.z) > .985) {
    let s = fract((p.x + select(-p.y, p.y, h.n.z > 0)) * .7071 / .42) - .5;
    let f2 = 1 - smoothstep(.22, .6, (fp.x + fp.y) * .7071 / .42);
    n = normalize(n + vec3f(1, 1, 0) * s * .22 * f2);
  }
  if (kind == 5) {
    let s = hash(floor(p.xy * 5) + floor(p.z * 5) * 17.3);
    rough = select(rough, .12, s > .965);
    spec = select(spec, .9, s > .965);
  }
  var c = light(p, n, base, rough, spec, v, true);
  if (kind == 3) {
    let e = pow(clamp(1 - dot(n, v), 0, 1), 2);
    c = mix(c, base * (u.scol.rgb * .75 + u.lcol.rgb * .28) + room(refract(-v, n, .72), .35) * .5 * (base * .7 + .3), .55 * (1 - e));
  }
  if (u.mode.w > 0) {
    let below = u.cut.x - p.z;
    let dh = length(p.xy - u.hot.xy) / max(u.map.z * .2, 5);
    c += u.mode.w * vec3f(1.1, .25, .035) * exp(-below / max(u.cut.y * .012, .35)) * (.12 + exp(-dh * dh * 2));
  }
  return c;
}

fn diff(c:vec3f, px:vec4f, t:f32, grazing:f32, own:bool) -> vec3f {
  if (u.mode.z == 0) {
    return c;
  }
  let g = textureLoad(ghostT, vec2i(px.xy), 0);
  let e = max(.16, u.hot.w * 1.2) / max(grazing, .16);
  if (g.w > 0 && g.w < t - e) {
    return mix(c, vec3f(.95, .11, .06) * (g.x * .8 + .12), .66);
  }
  if (own && (g.w == 0 || t < g.w - e)) {
    return mix(c, vec3f(.0, .5, .55) * (dot(c, vec3f(.33)) * .7 + .4), .78);
  }
  return c;
}

@fragment fn fs(i:V, @builtin(front_facing) front:bool) -> @location(0) vec4f {
  let f = normalize(cross(dpdx(i.w), dpdy(i.w)));
  let h = hit(i, front, f);
  let v = normalize(u.eye.xyz - h.p);
  let c = plastic(i, h, v, fwidth(h.p));
  if (i.w.z > u.cut.x || (!h.open && through(i.p.xy, i.m, .5 * abs(dot(h.n, v)) + .08))) {
    discard;
  }
  return vec4f(diff(c, i.p, distance(u.eye.xyz, h.p), abs(dot(h.n, v)), true), 1);
}

@fragment fn fsGhost(i:V, @builtin(front_facing) front:bool) -> @location(0) vec4f {
  let f = normalize(cross(dpdx(i.w), dpdy(i.w)));
  let h = hit(i, front, f);
  if (i.w.z > u.cut.x) {
    discard;
  }
  let L = normalize(u.ldir.xyz);
  return vec4f(vec3f(max(dot(h.n, L), 0) + .3 + .2 * h.n.z), distance(u.eye.xyz, h.p));
}

// the cutting mat
struct F {
  @builtin(position) p:vec4f,
  @location(0) w:vec3f,
};
@vertex fn vsMat(@builtin(vertex_index) k:u32) -> F {
  let q = vec2f(f32(k & 1), f32(k >> 1)) * 2 - 1;
  let w = vec3f(q * u.hot.z * 14, -.03);
  return F(u.vp * vec4f(w, 1), w);
}

fn grid(p:vec2f, s:f32, w:f32) -> f32 {
  let q = p / s;
  let e = fwidth(q);
  let d = abs(fract(q - .5) - .5);
  let g = 1 - smoothstep(vec2f(w / s) - e * .5, vec2f(w / s) + e, d);
  return max(g.x, g.y) * clamp(1.3 - max(e.x, e.y) * 2.2, 0, 1);
}

@fragment fn fsMat(i:F) -> @location(0) vec4f {
  let v = normalize(u.eye.xyz - i.w);
  let n = vec3f(0, 0, 1);
  let far = length(i.w.xy) / u.hot.z;
  let g = max(grid(i.w.xy, 25.4, .22), grid(i.w.xy, 12.7, .1) * .32);
  let diag = abs(i.w.x + i.w.y) * .7071;
  let e = fwidth(diag);
  let ln = max(g, (1 - smoothstep(.2, .2 + e * 1.4, diag)) * .5);
  let grain = hash(floor(i.w.xy * 3)) * .006;
  if (u.mode.y > 0) {
    var sh = lit(lampT, u.lamp, i.w + n * u.hot.w, select(1.6, 0.0, u.mode.x > 0));
    var a = 0.0;
    if (u.mode.x > 0) {
      a = (1 - lit(skyT, u.sky, i.w + n * u.hot.w, 0)) * u.sdir.z * .85;
    }
    let fade = 1 - smoothstep(1.2, 2.1, far);
    return vec4f(0, 0, 0, clamp((1 - sh) * .78 + a, 0, .92) * fade);
  }
  let base = vec3f(.0075, .0072, .0074) + grain * .5 + vec3f(.13, .115, .095) * ln;
  let pool = mix(1.0, .12, smoothstep(.55, 3.1, far));
  let c = light(i.w, n, base, .62, .03, v, true) * pool;
  return vec4f(diff(mix(c, u.scol.rgb * .012 + u.lcol.rgb * .0035, smoothstep(2.2, 6.5, far)), i.p, distance(u.eye.xyz, i.w), abs(v.z), false), 1);
}

// averaging and display
@vertex fn vsFull(@builtin(vertex_index) k:u32) -> @builtin(position) vec4f {
  return vec4f(f32(k & 1) * 4 - 1, f32(k >> 1) * 4 - 1, 0, 1);
}

@group(0) @binding(1) var aT:texture_2d<f32>;
@group(0) @binding(2) var bT:texture_2d<f32>;
@group(0) @binding(3) var<uniform> r:vec4f; // share of the averaged image, brightest value the screen can show, desk
@fragment fn fsCopy(@builtin(position) p:vec4f) -> @location(0) vec4f {
  return textureLoad(aT, vec2i(p.xy), 0);
}

@fragment fn fsShow(@builtin(position) p:vec4f) -> @location(0) vec4f {
  let q = vec2i(p.xy);
  let s = mix(textureLoad(aT, q, 0), textureLoad(bT, q, 0), r.x);
  let x = max(s.rgb, vec3f(0)) * 1.12;
  let k = .72;
  let top = r.y - k;
  let c = select(x, k + top * (1 - exp(-(x - k) / top)), x > vec3f(k));
  let g = select(1.055 * pow(c, vec3f(1 / 2.4)) - .055, c * 12.92, c < vec3f(.0031308));
  return vec4f(g * select(1.0, s.a, r.z > 0) + (hash(p.xy) - .5) / 255 * s.a, s.a);
}
