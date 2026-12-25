// Measures how far every spot on the cut is from a wall, by jump flooding: every spot asks its neighbors, at ever
// smaller distances, for the closest wall they know. T the cut (1 is solid), A and B take turns holding the closest
// wall as x and y in 16 bits each, D the distance in mm. s.x is the jump, s.y says whose turn it is, s.z mm per cell.

@group(0) @binding(0) var T:texture_2d<f32>;
@group(0) @binding(1) var<storage,read_write> A:array<u32>;
@group(0) @binding(2) var<storage,read_write> B:array<u32>;
@group(0) @binding(3) var<storage,read_write> D:array<f32>;
@group(0) @binding(4) var<uniform> s:vec4f;
const N = 1024;
const NONE = 0xffffffffu;
fn solid(p:vec2i) -> bool {
  return textureLoad(T, clamp(p, vec2i(0), vec2i(N - 1)), 0).r > .5;
}

@compute @workgroup_size(8, 8) fn seed(@builtin(global_invocation_id) g:vec3u) {
  let p = vec2i(g.xy);
  let k = g.y * N + g.x;
  A[k] = select(g.x | (g.y << 16), NONE, solid(p));
}

@compute @workgroup_size(8, 8) fn step(@builtin(global_invocation_id) g:vec3u) {
  let p = vec2i(g.xy);
  let j = i32(s.x);
  let odd = s.y > 0;
  var best = NONE;
  var bd = 1e12;
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let q = p + vec2i(x, y) * j;
      if (any(q < vec2i(0)) || any(q >= vec2i(N))) {
        continue;
      }
      let k = u32(q.y * N + q.x);
      var c:u32;
      if (odd) {
        c = B[k];
      } else {
        c = A[k];
      }
      if (c == NONE) {
        continue;
      }
      let d = vec2f(p - vec2i(i32(c & 0xffff), i32(c >> 16)));
      let e = dot(d, d);
      if (e < bd) {
        bd = e;
        best = c;
      }
    }
  }
  let k = g.y * N + g.x;
  if (odd) {
    A[k] = best;
  } else {
    B[k] = best;
  }
}

@compute @workgroup_size(8, 8) fn measure(@builtin(global_invocation_id) g:vec3u) {
  let k = g.y * N + g.x;
  let c = A[k];
  if (c == NONE) {
    D[k] = 99;
    return;
  }
  let d = vec2f(vec2i(g.xy) - vec2i(i32(c & 0xffff), i32(c >> 16)));
  D[k] = max(length(d) - .5, 0) * s.z;
}
