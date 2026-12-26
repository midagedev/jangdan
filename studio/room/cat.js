// 고양이. 둥근 덩어리들을 녹여 붙인 뒤(부호 거리) 한 겹의 껍질로 뜬다.
import * as T from '../lib/three.module.js';
import { cel } from './ink.js';
import { Kit, at, ball, hex } from './kit.js';

const len = Math.hypot, mix = (a, b, k) => { const h = Math.max(0, Math.min(1, 0.5 + 0.5 * (b - a) / k)); return b + (a - b) * h - k * h * (1 - h); };
const egg = (x, y, z, a, b, c, p, q, r) => { x -= a; y -= b; z -= c; const k0 = len(x / p, y / q, z / r), k1 = len(x / p / p, y / q / q, z / r / r); return k1 < 1e-6 ? -Math.min(p, q, r) : k0 * (k0 - 1) / k1; };
const limb = (x, y, z, a, b, r) => { const d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]], v = [x - a[0], y - a[1], z - a[2]], t = Math.max(0, Math.min(1, (v[0] * d[0] + v[1] * d[1] + v[2] * d[2]) / (d[0] ** 2 + d[1] ** 2 + d[2] ** 2))); return len(v[0] - d[0] * t, v[1] - d[1] * t, v[2] - d[2] * t) - r; };

/** 표면 그물(surface nets): 거리가 0인 곳을 부드러운 그물로 뜬다. */
function skin(f, lo, hi, step) {
  const n = lo.map((a, i) => Math.ceil((hi[i] - a) / step) + 1), at3 = (i, j, k) => (k * n[1] + j) * n[0] + i, d = new Float32Array(n[0] * n[1] * n[2]);
  for (let k = 0; k < n[2]; k++) for (let j = 0; j < n[1]; j++) for (let i = 0; i < n[0]; i++) d[at3(i, j, k)] = f(lo[0] + i * step, lo[1] + j * step, lo[2] + k * step);
  const id = new Int32Array(d.length).fill(-1), P = [], I = [];
  for (let k = 0; k < n[2] - 1; k++) for (let j = 0; j < n[1] - 1; j++) for (let i = 0; i < n[0] - 1; i++) {
    let c = 0, x = 0, y = 0, z = 0; const v = (a, b, e) => d[at3(i + a, j + b, k + e)]; const s0 = v(0, 0, 0) < 0; let all = true; for (let q = 1; q < 8 && all; q++) if ((v(q & 1, q >> 1 & 1, q >> 2) < 0) !== s0) all = false; if (all) continue;
    for (const [a, b] of EDGES) { const p = v(...a), q = v(...b); if ((p < 0) === (q < 0)) continue; const t = p / (p - q); c++; x += a[0] + (b[0] - a[0]) * t; y += a[1] + (b[1] - a[1]) * t; z += a[2] + (b[2] - a[2]) * t; }
    id[at3(i, j, k)] = P.length / 3; P.push(lo[0] + (i + x / c) * step, lo[1] + (j + y / c) * step, lo[2] + (k + z / c) * step);
  }
  for (let k = 1; k < n[2] - 1; k++) for (let j = 1; j < n[1] - 1; j++) for (let i = 1; i < n[0] - 1; i++) { const a = d[at3(i, j, k)] < 0; for (const [ax, u, w] of [[[1, 0, 0], [0, 1, 0], [0, 0, 1]], [[0, 1, 0], [0, 0, 1], [1, 0, 0]], [[0, 0, 1], [1, 0, 0], [0, 1, 0]]]) { if ((d[at3(i + ax[0], j + ax[1], k + ax[2])] < 0) === a) continue; const q = [id[at3(i, j, k)], id[at3(i - u[0], j - u[1], k - u[2])], id[at3(i - u[0] - w[0], j - u[1] - w[1], k - u[2] - w[2])], id[at3(i - w[0], j - w[1], k - w[2])]]; if (q.some((e) => e < 0)) continue; a ? I.push(q[0], q[1], q[2], q[0], q[2], q[3]) : I.push(q[0], q[2], q[1], q[0], q[3], q[2]); } }
  const N = new Float32Array(P.length), h = step * 0.5; for (let i = 0; i < P.length; i += 3) { const [x, y, z] = [P[i], P[i + 1], P[i + 2]], g = [f(x + h, y, z) - f(x - h, y, z), f(x, y + h, z) - f(x, y - h, z), f(x, y, z + h) - f(x, y, z - h)], l = len(...g) || 1; N[i] = g[0] / l; N[i + 1] = g[1] / l; N[i + 2] = g[2] / l; }
  const g = new T.BufferGeometry(); g.setAttribute('position', new T.Float32BufferAttribute(P, 3)); g.setAttribute('normal', new T.BufferAttribute(N, 3)); g.setAttribute('uv', new T.BufferAttribute(new Float32Array(P.length / 3 * 2), 2)); g.setIndex(I); return g;
}
const EDGES = []; for (let a = 0; a < 8; a++) for (const b of [1, 2, 4]) if (!(a & b)) EDGES.push([[a & 1, a >> 1 & 1, a >> 2], [(a | b) & 1, (a | b) >> 1 & 1, (a | b) >> 2]]);

export function cat(scene) {
  const all = new T.Group(), body = new T.Group(), head = new T.Group(); all.add(body); body.add(head); scene.add(all); all.position.set(7.3, 0.05, 8.3); all.rotation.y = Math.PI + 0.42;
  const FUR = hex('#cf7a35'), DARK = hex('#a65422'), PALE = hex('#ead2a6');
  const trunk = (x, y, z) => { x = Math.abs(x); let d = egg(x, y, z, 0, 0.98, -0.3, 1.0, 0.96, 1.08); d = mix(d, egg(x, y, z, 0, 1.8, 0.12, 0.7, 1.05, 0.72), 0.42); d = mix(d, egg(x, y, z, 0, 2.15, 0.34, 0.52, 0.62, 0.52), 0.3); d = mix(d, egg(x, y, z, 0.74, 0.62, 0.06, 0.38, 0.58, 0.74), 0.2); d = mix(d, egg(x, y, z, 0.8, 0.15, 0.78, 0.2, 0.14, 0.34), 0.12); d = mix(d, limb(x, y, z, [0.3, 1.6, 0.62], [0.27, 0.2, 0.92], 0.2), 0.16); return mix(d, egg(x, y, z, 0.27, 0.13, 1.06, 0.21, 0.14, 0.27), 0.08); };
  const stripe = (x, y, z) => { if (z > 0.5 && y > 0.9 && Math.abs(x) < 0.42) return PALE; if (y < 0.3 && z > 0.6) return PALE; const w = Math.sin(y * 7.2 + Math.abs(x) * 1.9 + Math.sin(z * 3) * 0.5); return z < 0.35 && w > 0.55 && Math.abs(x) > 0.14 ? DARK : Math.abs(x) < 0.12 && z < 0.2 ? DARK : FUR; };
  const k = new Kit(); k.add(skin(trunk, [-1.35, -0.15, -1.6], [1.35, 3.1, 1.6], 0.075), null, { color: stripe, size: 1.6, id: 0.31 }); k.bake(body);
  const skull = (x, y, z) => { x = Math.abs(x); let d = egg(x, y, z, 0, 0, 0, 0.72, 0.6, 0.6); d = mix(d, egg(x, y, z, 0.3, -0.16, 0.34, 0.32, 0.28, 0.28), 0.16); return mix(d, egg(x, y, z, 0.1, -0.16, 0.56, 0.2, 0.15, 0.16), 0.1); };
  const h = new Kit(); h.add(skin(skull, [-1, -0.85, -0.85], [1, 0.85, 0.95], 0.06), null, { color: (x, y, z) => z > 0.42 && y < 0.0 && Math.abs(x) < 0.34 ? PALE : y > 0.22 && Math.abs(Math.sin(x * 9)) < 0.42 && z < 0.5 && Math.abs(x) < 0.45 ? DARK : FUR, size: 1.3, id: 0.78 });
  const cone = new T.ConeGeometry(0.29, 0.62, 14, 3), ear = (s) => at(s * 0.42, 0.62, -0.02, 0.05, s * 0.25, -s * 0.3, 1, 1, 0.5); for (const s of [-1, 1]) { h.add(cone, ear(s), { color: '#cf7a35', size: 0.8, id: s > 0 ? 0.12 : 0.18 }); h.add(new T.ConeGeometry(0.17, 0.42, 10), at(s * 0.415, 0.58, 0.11, 0.12, s * 0.25, -s * 0.3, 1, 1, 0.3), { color: '#8f4a3a', size: 0.3 }); }
  h.add(ball(0.065, 8), at(0, -0.08, 0.72, 0, 0, 0, 1.2, 0.8, 0.7), { color: '#8a4236', size: 0.2 });
  for (const s of [-1, 1]) h.add(new T.TorusGeometry(0.075, 0.016, 5, 10, Math.PI), at(s * 0.075, -0.17, 0.71, 0.2, s * 0.3, Math.PI), { color: '#4a2418', size: 0 }); h.bake(head); head.position.set(0, 2.98, 0.42);
  const eye = new Kit(); for (const s of [-1, 1]) { eye.add(ball(0.125, 12), at(s * 0.27, 0, 0, 0, s * 0.42, 0, 1, 1.05, 0.4), { color: '#e2c25c', size: 0.4 }); eye.add(ball(0.09, 10), at(s * 0.262, 0, 0.032, 0, s * 0.42, 0, 0.62, 1.1, 0.4), { color: '#15191a', size: 0 }); } const eyes = eye.bake(new T.Group(), { casts: false }); eyes.position.set(0, 0.07, 0.545); head.add(eyes);
  const lid = new Kit(); for (const s of [-1, 1]) lid.add(new T.TorusGeometry(0.115, 0.022, 5, 12, Math.PI), at(s * 0.27, 0.03, 0.02, 0.1, s * 0.42, Math.PI), { color: '#3a1d12', size: 0 }); const lids = lid.bake(new T.Group(), { casts: false }); lids.position.copy(eyes.position); head.add(lids);
  // 꼬리는 매번 다시 휜다.
  const R = 26, M = 8, tail = new T.BufferGeometry(), P = new Float32Array(R * M * 3), N = new Float32Array(R * M * 3), CO = new Uint8Array(R * M * 4), INK = new Float32Array(R * M * 4), idx = [];
  for (let i = 0; i < R; i++) for (let j = 0; j < M; j++) { const o = i * M + j, c = i > R - 6 ? DARK : i % 6 < 2 ? DARK : FUR; CO.set([...c, 255], o * 4); INK.set([0.55, 0.9, 0, 1], o * 4); if (i < R - 1) { const a = o, b = i * M + (j + 1) % M; idx.push(a, b, a + M, b, b + M, a + M); } }
  tail.setAttribute('position', new T.BufferAttribute(P, 3).setUsage(T.DynamicDrawUsage)); tail.setAttribute('normal', new T.BufferAttribute(N, 3).setUsage(T.DynamicDrawUsage)); tail.setAttribute('uv', new T.BufferAttribute(new Float32Array(R * M * 2), 2)); tail.setAttribute('aColor', new T.BufferAttribute(CO, 4, true)); tail.setAttribute('aInk', new T.BufferAttribute(INK, 4)); tail.setIndex(idx); const tm = new T.Mesh(tail, cel({ side: T.DoubleSide })); tm.frustumCulled = false; tm.layers.enable(1); body.add(tm);
  const X = new Float32Array(R), Y = new Float32Array(R), Z = new Float32Array(R);
  const wag = (sway, lift) => { // 엉덩이에서 나와 바닥을 타고 옆으로 감긴다
    let a = -1.5, x = 0.15, y = 0.42, z = -1.05; for (let i = 0; i < R; i++) { const t = i / (R - 1); X[i] = x; Y[i] = y; Z[i] = z; a += 0.036 + 0.085 * t * (1 + sway * 1.1) + 0.02; const s = 0.135; x += Math.cos(a) * s; z += Math.sin(a) * s; y += ((0.15 + lift * Math.max(0, t - 0.55) * 2.6) - y) * 0.22; }
    for (let i = 0; i < R; i++) { const p = Math.max(0, i - 1), q = Math.min(R - 1, i + 1); let tx = X[q] - X[p], ty = Y[q] - Y[p], tz = Z[q] - Z[p]; const l = len(tx, ty, tz); tx /= l; ty /= l; tz /= l; const sx = -tz, sz = tx, sl = len(sx, sz) || 1, ux = -ty * sz / sl, uy = (tx * sz - tz * sx) / sl, uz = ty * sx / sl, r = i === R - 1 ? 0.02 : 0.165 * (1 - 0.18 * i / R) * (i > R - 4 ? 0.8 : 1); for (let j = 0; j < M; j++) { const b = j / M * 6.283, c = Math.cos(b), s = Math.sin(b), nx = sx / sl * c + ux * s, ny = uy * s, nz = sz / sl * c + uz * s, o = (i * M + j) * 3; P[o] = X[i] + nx * r; P[o + 1] = Y[i] + Math.abs(uy) * 0 + ny * r; P[o + 2] = Z[i] + nz * r; N[o] = nx; N[o + 1] = ny; N[o + 2] = nz; } }
    tail.attributes.position.needsUpdate = tail.attributes.normal.needsUpdate = true;
  };
  wag(0, 0); let yaw = 0, pitch = 0, look = 0, blink = 0, hop = 0;
  return { all, head, pet() { look = 3.2; hop = 1; }, center: new T.Vector3(7.3, 1.9, 8.3),
    update(dt, t, mind, busy, still) {
      const beat = mind.playing ? 1 - Math.min(1, (mind.tick / 960 % 1) * 1.6) : 0, p = mind.power ?? 0; look = Math.max(0, look - dt); hop *= Math.exp(-dt * 5);
      const wy = look > 0 ? 2.05 : busy ? -0.95 : 0.18 * Math.sin(t * 0.21) + 0.12, wp = look > 0 ? -0.05 : busy ? -0.28 : -0.06 + (still ? 0 : beat * 0.07 * (0.4 + p)); yaw += (wy - yaw) * Math.min(1, dt * 4.5); pitch += (wp - pitch) * Math.min(1, dt * 14);
      head.rotation.set(pitch, yaw, 0.05 * Math.sin(t * 0.37)); head.position.y = 2.98 - (still ? 0 : beat * 0.045 * (0.3 + p)); const br = Math.sin(t * 1.7) * 0.008; body.scale.set(1 + br, 1 - br + hop * 0.03, 1 + br);
      if (t > blink) blink = t + 2.4 + Math.random() * 4; const shut = blink - t < 0.13 || (look <= 0 && !busy); eyes.visible = !shut; lids.visible = shut;
      if (!still) wag(0.5 * Math.sin(t * 0.9) + (mind.playing ? 0.35 * Math.sin(mind.tick / 960 * Math.PI) * p : 0), busy ? 0.55 + 0.3 * Math.sin(t * 5) : 0.12 + 0.1 * Math.sin(t * 0.6));
    } };
}
