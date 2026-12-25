// Works out smooth normals: every triangle adds its own to its three corners, weighed by the angle there.
// P positions, I triangle corners, A the sums (whole numbers, since only those can be added atomically), N the result.
// n.x is the number of triangles and n.y the number of corners.

@group(0) @binding(0) var<storage,read> P:array<vec4f>;
@group(0) @binding(1) var<storage,read> I:array<u32>;
@group(0) @binding(2) var<storage,read_write> A:array<atomic<i32>>;
@group(0) @binding(3) var<storage,read_write> N:array<vec4f>;
@group(0) @binding(4) var<uniform> n:vec4u;
@compute @workgroup_size(128) fn gather(@builtin(global_invocation_id) g:vec3u) {
  let t = g.x + g.y * 65535 * 128;
  if (t >= n.x) {
    return;
  }
  let k = vec3u(I[t * 3], I[t * 3 + 1], I[t * 3 + 2]);
  let p = array<vec3f,3>(P[k.x].xyz, P[k.y].xyz, P[k.z].xyz);
  let c = cross(p[1] - p[0], p[2] - p[0]);
  let l = length(c);
  if (l < 1e-12) {
    return;
  }
  for (var i = 0u; i < 3; i++) {
    let a = p[(i + 1) % 3] - p[i];
    let b = p[(i + 2) % 3] - p[i];
    let w = atan2(l, dot(a, b));
    let q = vec3i(c / l * w * 32768);
    for (var j = 0u; j < 3; j++) {
      atomicAdd(&A[k[i] * 3 + j], q[j]);
    }
  }
}

@compute @workgroup_size(128) fn finish(@builtin(global_invocation_id) g:vec3u) {
  let v = g.x + g.y * 65535 * 128;
  if (v >= n.y) {
    return;
  }
  let q = vec3f(f32(atomicLoad(&A[v * 3])), f32(atomicLoad(&A[v * 3 + 1])), f32(atomicLoad(&A[v * 3 + 2])));
  N[v] = vec4f(q / max(length(q), 1), 0);
}
