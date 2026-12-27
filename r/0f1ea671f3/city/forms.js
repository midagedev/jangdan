// 낮은 건물의 꼴. 하나하나가 1×1×1 상자 안의 모양이고, 자리와 크기는 blocks.js가 준다. 중간 높이 탑의 짜임(기둥, 띠, 물러난 왕관부)은
// three.js 예제 SkyscraperGenerator.js(MIT License, Copyright 2010-2026 three.js authors)의 문법에서 배웠다.
import * as T from './lib/three.module.js';
import { dice } from './hand.js';
/** 부분: 0 창 있는 벽, 1 민벽, 2 평지붕, 3 풀과 나무, 4 유리, 5 그늘, 6 켜진 판, 7 기운 지붕 */
class Form {
  P = []; N = []; F = []; I = [];
  quad(p, part, lim = 1) { const [a, b, c] = p, u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]], v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]], n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]], l = Math.hypot(...n) || 1, o = this.P.length / 3; for (const q of p) { this.P.push(...q); this.N.push(n[0] / l, n[1] / l, n[2] / l); this.F.push(part, lim); } for (let i = 2; i < p.length; i++) this.I.push(o, o + i - 1, o + i); }
  box(x0, x1, z0, z1, y0, y1, side = 0, top = 2) { const q = (a, b) => this.quad([[a[0], y0, a[1]], [b[0], y0, b[1]], [b[0], y1, b[1]], [a[0], y1, a[1]]], side, y1); q([x0, z1], [x1, z1]); q([x1, z1], [x1, z0]); q([x1, z0], [x0, z0]); q([x0, z0], [x0, z1]); if (top !== null) this.quad([[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]], top); return this; }
  /** 박공: 용마루가 x를 따라간다 */
  gable(x0, x1, z0, z1, y0, y1, y2, part = 7, end = 0, over = 0.03) { this.box(x0, x1, z0, z1, y0, y1, 0, null); const m = (z0 + z1) / 2; this.quad([[x1, y1, z1], [x1, y1, z0], [x1, y2, m]], end, y1); this.quad([[x0, y1, z0], [x0, y1, z1], [x0, y2, m]], end, y1); this.quad([[x0 - over, y1 - over, z1 + over], [x1 + over, y1 - over, z1 + over], [x1 + over, y2, m], [x0 - over, y2, m]], part); this.quad([[x1 + over, y1 - over, z0 - over], [x0 - over, y1 - over, z0 - over], [x0 - over, y2, m], [x1 + over, y2, m]], part); return this; }
  ring(x, z, r0, r1, y0, y1, n, part = 1, top = 2) { const p = (i, r) => [x + Math.sin((i / n) * 6.2832) * r, z + Math.cos((i / n) * 6.2832) * r]; for (let i = 0; i < n; i++) { const a = p(i, r0), b = p(i + 1, r0), c = p(i + 1, r1), d = p(i, r1); this.quad(r1 > 0.001 ? [[a[0], y0, a[1]], [b[0], y0, b[1]], [c[0], y1, c[1]], [d[0], y1, d[1]]] : [[a[0], y0, a[1]], [b[0], y0, b[1]], [x, y1, z]], part, y1); } if (top !== null && r1 > 0.001) this.quad(Array.from({ length: n }, (_, i) => { const q = p(i, r1); return [q[0], y1, q[1]]; }), top); return this; }
  bake() { const g = new T.InstancedBufferGeometry(); g.setAttribute('position', new T.Float32BufferAttribute(this.P, 3)); g.setAttribute('normal', new T.Float32BufferAttribute(this.N, 3)); g.setAttribute('aF', new T.Float32BufferAttribute(this.F, 2)); g.setIndex(this.I); g.tris = this.I.length / 3; return g; }
}
const f = () => new Form(), h = 0.5;
function mid(seed) { // 중간 높이의 탑: 기둥과 띠, 물러난 왕관부
  const r = dice(seed), q = f(), n = 2 + Math.floor(r() * 3); let y = 0, w = h, d = h; for (let t = 0; t < n; t++) { const y1 = t === n - 1 ? 0.88 + 0.05 * r() : y + (0.9 - y) * (0.4 + 0.3 * r()), bay = 3 + Math.floor(r() * 3); q.box(-w, w, -d, d, y, y1); q.box(-w - 0.02, w + 0.02, -d - 0.02, d + 0.02, y1 - 0.018, y1 + 0.004, 1); for (let i = 0; i <= bay; i++) { const s = -1 + (2 * i) / bay; q.box(s * w - 0.018, s * w + 0.018, d, d + 0.03, y, y1 + 0.012, 1); q.box(w, w + 0.03, s * d - 0.018, s * d + 0.018, y, y1 + 0.012, 1); q.box(-w - 0.03, -w, s * d - 0.018, s * d + 0.018, y, y1 + 0.012, 1); } y = y1; w *= 0.62 + 0.2 * r(); d *= 0.62 + 0.2 * r(); }
  const c = seed % 4; if (c === 0) q.ring(0, 0, w, 0, y, 1, 4, 7, null); else if (c === 1) { q.box(-w * 0.5, w * 0.5, -d * 0.5, d * 0.5, y, y + 0.05, 1); q.ring(0, 0, 0.03, 0.005, y + 0.05, 1.14, 5, 1); } else if (c === 2) q.box(-w, -w * 0.5, -d, d, y, 1, 1).box(w * 0.5, w, -d, d, y, 1, 1); else { q.ring(w * 0.3, 0, w * 0.4, w * 0.4, y + 0.03, y + 0.09, 8, 1, null).ring(w * 0.3, 0, w * 0.44, 0, y + 0.09, y + 0.12, 8, 7); }
  return q;
}
const FORMS = {
  box: () => f().box(-h, h, -h, h, 0, 1),
  fill: () => f().box(-h, h, -h, h, 0, 1),
  farbox: () => f().box(-h, h, -h, h, 0, 1),
  gable: () => f().gable(-0.47, 0.47, -0.47, 0.47, 0, 0.56, 1).box(0.2, 0.3, -0.24, -0.12, 0.7, 1.04, 1),
  saw: () => { const q = f().box(-h, h, -h, h, 0, 0.6, 0, null); for (let i = 0; i < 4; i++) { const a = -h + i / 4, b = a + 0.25; q.quad([[b, 0.6, h], [b, 0.6, -h], [b, 1, -h], [b, 1, h]], 4); q.quad([[a, 0.6, h], [b, 1, h], [b, 1, -h], [a, 0.6, -h]], 7); q.quad([[a, 0.6, h], [b, 0.6, h], [b, 1, h]], 1); q.quad([[b, 0.6, -h], [a, 0.6, -h], [b, 1, -h]], 1); } return q; },
  tank: () => { const q = f().box(-h, h, -h, h, 0, 0.74).box(-0.4, -0.08, -0.38, -0.02, 0.74, 0.84, 1); for (const [x, z] of [[0.1, 0], [0.34, 0], [0.1, 0.26], [0.34, 0.26]]) q.box(x - 0.012, x + 0.012, z - 0.012, z + 0.012, 0.74, 0.82, 5, null); return q.ring(0.22, 0.13, 0.17, 0.17, 0.82, 0.95, 8, 1, null).ring(0.22, 0.13, 0.19, 0, 0.95, 1.02, 8, 7); },
  ell: () => f().box(-h, -0.08, -h, h, 0, 1).box(-0.08, h, -h, -0.06, 0, 0.82).box(-0.4, -0.2, -0.3, -0.1, 1, 1.09, 1),
  court: () => { const q = f().box(-h, h, 0.27, h, 0, 0.8).box(-h, h, -h, -0.27, 0, 1).box(-h, -0.28, -0.27, 0.27, 0, 0.9).box(0.28, h, -0.27, 0.27, 0, 0.9); q.quad([[-0.28, 0.03, 0.27], [0.28, 0.03, 0.27], [0.28, 0.03, -0.27], [-0.28, 0.03, -0.27]], 3); return q; },
  terrace: () => { const q = f(); for (let i = 0; i < 4; i++) q.box(-h, h, -h, h - i * 0.24, i / 4, (i + 1) / 4, 0, i < 3 ? 3 : 2); return q.box(-0.1, 0.1, -h, -0.3, 1, 1.1, 1); },
  drum: () => f().ring(0, 0, h, h, 0, 0.86, 14, 1, null).ring(0, 0, 0.53, 0.53, 0.4, 0.46, 14, 1).ring(0, 0, h, 0.12, 0.86, 1, 14, 2),
  dome: () => { const q = f().ring(0, 0, 0.46, 0.46, 0, 0.42, 16, 0, null).ring(0, 0, 0.5, 0.5, 0.42, 0.48, 16, 1); for (let i = 0; i < 4; i++) q.ring(0, 0, 0.44 * Math.cos(i * 0.36), 0.44 * Math.cos((i + 1) * 0.36), 0.48 + 0.46 * Math.sin(i * 0.36), 0.48 + 0.46 * Math.sin((i + 1) * 0.36), 16, 7, i === 3 ? 6 : null); return q.box(-0.2, 0.2, 0.36, 0.5, 0, 0.34, 1); },
  slab: () => { const q = f().box(-h, h, -0.4, 0.4, 0, 0.94); for (const x of [-0.3, 0.1]) q.box(x, x + 0.09, -h, -0.36, 0, 1.05, 1); for (let i = 1; i < 6; i++) q.box(-h, h, 0.4, h, (i * 0.94) / 6 - 0.02, (i * 0.94) / 6 + 0.012, 1); return q; },
  church: () => { const q = f().gable(-0.2, h, -0.3, 0.3, 0, 0.3, 0.52).box(-h, -0.16, -0.18, 0.18, 0, 0.66, 1).ring(-0.33, 0, 0.27, 0, 0.66, 1, 4, 7, null); q.quad([[-0.41, 0.5, 0.186], [-0.25, 0.5, 0.186], [-0.25, 0.62, 0.186], [-0.41, 0.62, 0.186]], 6); return q; },
  glass: () => f().gable(-0.48, 0.48, -0.46, 0.46, 0, 0.5, 1, 4, 4),
  step: () => { const q = f(); for (let i = 0; i < 4; i++) { const w = h - i * 0.115; q.box(-w, w, -w, w, i / 4, (i + 1) / 4); } return q; },
  tree: () => f().ring(0, 0, 0.5, 0.34, 0.12, 0.6, 6, 3, null).ring(0, 0, 0.36, 0, 0.55, 1, 6, 3),
  palm: () => { const q = f().ring(0, 0, 0.05, 0.035, 0, 0.86, 4, 1); for (let i = 0; i < 6; i++) { const a = (i / 6) * 6.283, s = Math.sin(a), c = Math.cos(a), t = [c * 0.12, -s * 0.12]; q.quad([[-t[0], 0.86, -t[1]], [t[0], 0.86, t[1]], [s * 0.32 + t[0], 0.98, c * 0.32 + t[1]], [s * 0.32 - t[0], 0.98, c * 0.32 - t[1]]], 3); q.quad([[s * 0.32 - t[0], 0.98, c * 0.32 - t[1]], [s * 0.32 + t[0], 0.98, c * 0.32 + t[1]], [s * 0.56, 0.78, c * 0.56]], 3); } return q; },
  stack: () => f().ring(0, 0, 0.5, 0.32, 0, 0.94, 8, 1, null).ring(0, 0, 0.4, 0.4, 0.92, 1, 8, 6, 5),
  sign: () => f().box(-0.4, -0.34, -0.06, 0.06, 0, 0.3, 5, null).box(0.34, 0.4, -0.06, 0.06, 0, 0.3, 5, null).box(-h, h, -0.12, 0.12, 0.26, 1, 6, 1),
  arch: () => { const q = f(); for (const z of [-0.42, 0.42]) for (let i = 0; i < 10; i++) { const a = i / 10, b = (i + 1) / 10, y = (u) => Math.sin(u * Math.PI) * 0.92; q.quad([[a - h, y(a), z], [b - h, y(b), z], [b - h, y(b) + 0.12, z], [a - h, y(a) + 0.12, z]], 1); if (i) q.box(a - h - 0.004, a - h + 0.004, z - 0.02, z + 0.02, 0, y(a), 1, null); } return q; },
  lantern: () => { const q = f(); for (const x of [-0.49, 0.49]) q.box(x - 0.01, x + 0.01, -0.1, 0.1, 0, 0.95, 5, null); q.box(-0.49, 0.49, -0.05, 0.05, 0.92, 0.95, 5, 5); for (const x of [-0.36, -0.12, 0.12, 0.36]) q.ring(x, 0, 0.05, 0.085, 0.52, 0.66, 6, 6, null).ring(x, 0, 0.085, 0.045, 0.66, 0.90, 6, 6, 6); return q; },
  platform: () => { const q = f().box(-h, h, -h, h, 0, 0.24, 1); for (const z of [-0.40, 0.40]) q.box(-0.49, 0.49, z - 0.07, z + 0.07, 0.24, 0.27, 6, 6); for (let i = 0; i < 6; i++) q.box(-0.36 + i * 0.144, -0.345 + i * 0.144, -0.04, 0.04, 0.24, 0.9, 5, null); return q.box(-0.40, 0.40, -0.15, 0.15, 0.9, 1, 1); },
  train: () => { const q = f(); for (let i = 0; i < 4; i++) { const a = -h + i / 4 + 0.006, b = a + 0.238; q.box(a, b, -0.44, 0.44, 0.08, 0.96, 1).box(a + 0.01, b - 0.01, -h, h, 0.42, 0.76, 6, null); } return q; },
  mid0: () => mid(4), mid1: () => mid(9), mid2: () => mid(14), mid3: () => mid(19), mid4: () => mid(24), mid5: () => mid(29),
};
export const forms = () => Object.fromEntries(Object.entries(FORMS).map(([k, make]) => [k, make().bake()]));
