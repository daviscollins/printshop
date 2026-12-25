// The desk's shaders. The first draws the grain of the wood and the mat once for every size; the second lights it.

export const VERTEX = `#version 300 es
in vec2 corner;
void main() { gl_Position = vec4(corner, 0, 1); }`;

/*
  R  size of the desk in CSS pixels       M  the mat: x, y, width, height
  D  canvas pixels per CSS pixel          L  the lamp: left end, right end, y
  lit  how far the lamp is on             V  which way the phone leans
  K  how bright the lamp is               T  what's printed on the mat      B  the grain
*/
const COMMON = `#version 300 es
precision highp float;
out vec4 o;
uniform vec2 R, V;
uniform float D, lit, K;
uniform vec4 M;
uniform vec3 L;
uniform sampler2D T, B;

float hash(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3. - 2. * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
float layers(vec2 p) {
  float sum = 0., share = .5;
  for (int i = 0; i < 4; i++) { sum += share * noise(p); p = p * 2.03 + 17.1; share *= .5; }
  return sum;
}

// How far a spot is outside the mat, which has rounded corners. Negative on it.
float matEdge(vec2 p) {
  vec2 q = abs(p - M.xy - M.zw * .5) - M.zw * .5 + 13.;
  return length(max(q, 0.)) + min(max(q.x, q.y), 0.) - 13.;
}
float wood(vec2 p) {
  float y = p.y + (layers(p * vec2(.0022, .012)) - .5) * 34.;
  return layers(vec2(p.x * .007, y * .17)) * .75 + noise(vec2(p.x * .03, y * .85)) * .35
    - smoothstep(.62, .8, noise(vec2(p.x * .016, y * .62 + 9.))) * .55;
}
float pebbles(vec2 p) { return noise(p * 1.7) * .5 + noise(p * 3.3) * .5; }
`;

/** Slope in red and green, height in blue. */
export const GRAIN =
  COMMON +
  `
void main() {
  vec2 p = vec2(gl_FragCoord.x, R.y * D - gl_FragCoord.y) / D;
  vec2 slope;
  float height;
  if (matEdge(p) > .8) {
    height = wood(p);
    slope = vec2(height - wood(p + vec2(2, 0)), height - wood(p + vec2(0, 1))) * 1.6;
  } else {
    height = pebbles(p);
    slope = vec2(height - pebbles(p + vec2(.6, 0)), height - pebbles(p + vec2(0, .6))) * .6;
  }
  o = vec4(slope + .5, clamp(height, 0., 1.), 1);
}
`;

export const LIGHT =
  COMMON +
  `
// Light from a bar between a and b, added to what's spread out (df) and what's reflected (sp).
void bar(vec3 P, vec3 N, vec3 a, vec3 b, vec3 color, float reach, float gloss, inout vec3 df, inout vec3 sp) {
  vec3 ab = b - a;
  float t = clamp(dot(P - a, ab) / max(dot(ab, ab), 1.), 0., 1.);
  vec3 l = a + ab * t - P;
  float d = length(l);
  l /= d;
  float strength = 1. / (1. + pow(d / reach, 2.6));
  df += color * max(dot(N, l), 0.) * strength;
  vec3 halfway = normalize(l + normalize(vec3(V * .55, 1)));
  sp += color * pow(max(dot(N, halfway), 0.), gloss) * strength;
}

void main() {
  vec2 p = vec2(gl_FragCoord.x, R.y * D - gl_FragCoord.y) / D;
  float d = matEdge(p);
  vec4 grain = texelFetch(B, ivec2(gl_FragCoord.xy), 0);
  vec3 N, color;
  float gloss, shine, warmth = 1.; // how much of the light's color it shows
  if (d > .8) { // wood
    N = normalize(vec3((grain.rg - .5) / 1.6, 2.1));
    color = mix(vec3(.0085, .008, .0078), vec3(.034, .0295, .026), clamp(grain.b * 1.05, 0., 1.));
    gloss = 22.;
    shine = .075;
  } else { // mat, with a rounded edge
    vec2 slope = (grain.rg - .5) / .6, q = p - M.xy - M.zw * .5;
    float ink = texture(T, p / R).r;
    vec2 edge = smoothstep(-3.2, 0., d) * sign(q) * step(M.zw * .5 - 14., abs(q));
    N = normalize(vec3(slope * .17 * (1. - ink * .7) + edge * .85, 1));
    color = mix(vec3(.0062, .0064, .0067) + grain.b * .003, vec3(.5, .5, .49), ink * .8);
    gloss = mix(16., 30., ink);
    shine = .009 + .05 * length(V);
    warmth = .12; // black, whatever the light
  }

  // The lamp, and a warm one off to the left
  vec3 P = vec3(p, 0), df = vec3(0), sp = vec3(0);
  bar(P, N, vec3(L.x, L.z, 170), vec3(L.y, L.z, 170), mix(vec3(.93), vec3(1, .93, .82), warmth) * 2.5 * K * lit, 360., gloss, df, sp);
  bar(P, N, vec3(-40, -60, 300), vec3(-39, -60, 300), mix(vec3(.72), vec3(1, .70, .40), warmth) * (1.05 * lit + .42), 420., gloss, df, sp);
  vec3 ambient = mix(vec3(.085, .10, .14), mix(vec3(.2), vec3(.22, .20, .18), warmth), lit);

  float shadow = 1.; // of the mat, on the wood
  if (d > 0.) {
    vec2 away = normalize(p - vec2((L.x + L.y) * .5, L.z) + .01) * 7.;
    shadow = mix(.28, 1., smoothstep(-4., 17., matEdge(p - away)));
  }
  vec3 c = color * (df * shadow + ambient) + sp * shine * shadow;
  c *= 1. - .35 * smoothstep(.55, 1.15, length((p / R - vec2(.45, .35)) * vec2(.8, .9)));
  c *= 1.9;
  c = (c * (2.51 * c + .03)) / (c * (2.43 * c + .59) + .14); // like film
  c = pow(clamp(c, 0., 1.), vec3(1. / 2.2));
  o = vec4(c + (hash(p * D) - .5) / 200., 1);
}`;
