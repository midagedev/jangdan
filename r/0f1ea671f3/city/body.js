// 다섯 마천루의 몸통. 한 채는 열여섯 덩이이고, 덩이마다 평면이 다르다. 간판을 지워도 누구인지 보이게.
// 겉면의 문법(앞으로 나온 기둥, 들어간 창, 층 띠, 두 단 처마돌림, 물러난 왕관부)은 three.js 예제
// SkyscraperGenerator.js(MIT License, Copyright 2010-2026 three.js authors)에서 배웠다. 꼴은 여기서 새로 짓는다.
import * as T from './lib/three.module.js';
export const H0 = 16; const D = H0 - 1, PI = Math.PI;
/** 부분: 0 창, 1 벽, 2 띠, 3 윗면, 4 아랫면, 5 기둥, 6 목, 7 꼭대기, 8 나무, 9 그늘 */
class Clay {
  P = []; N = []; U = []; K = []; I = []; k = 0; R = 1; spin = 0;
  quad(p, n, uv, part) { const o = this.K.length, c = Math.cos(this.spin), s = Math.sin(this.spin), R = this.R; p.forEach(([x, y, z], i) => { this.P.push((x * c + z * s) * R, y, (z * c - x * s) * R); this.N.push(n[0] * c + n[2] * s, n[1], n[2] * c - n[0] * s); this.U.push(uv[i][0], uv[i][1], part); this.K.push(this.k); }); this.I.push(o, o + 1, o + 2, o, o + 2, o + 3); }
  /** 두 점을 잇는 벽. u는 왼쪽에서 오른쪽 */
  wall(a, b, y0, y1, part, u0 = 0, u1 = 1) { const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1, n = [-(b[1] - a[1]) / l, 0, (b[0] - a[0]) / l]; this.quad([[a[0], y0, a[1]], [b[0], y0, b[1]], [b[0], y1, b[1]], [a[0], y1, a[1]]], n, [[u0, 0], [u1, 0], [u1, 1], [u0, 1]], part); }
  lid(pts, y, up, part) { const c = pts.reduce((a, p) => [a[0] + p[0] / pts.length, a[1] + p[1] / pts.length], [0, 0]); for (let i = 0; i < pts.length; i += 2) { const a = pts[i], b = pts[(i + 1) % pts.length], d = pts[(i + 2) % pts.length]; this.quad([[c[0], y, c[1]], [a[0], y, a[1]], [b[0], y, b[1]], [d[0], y, d[1]]], [0, up, 0], [[0, 0], [0, 0], [0, 0], [0, 0]], part); } }
  prism(pts, y0, y1, side, top = 3, under = 4) { pts.forEach((a, i) => this.wall(a, pts[(i + 1) % pts.length], y0, y1, side)); if (top !== null) this.lid(pts, y1, 1, top); if (under !== null) this.lid(pts, y0, -1, under); }
  box(x, z, w, d, y0, y1, side = 2, top = 3, under = 4) { this.prism([[x - w, z + d], [x + w, z + d], [x + w, z - d], [x - w, z - d]], y0, y1, side, top, under); }
  /** 창이 있는 면: 들어간 창, 앞으로 나온 기둥. lanes = 이 면에 놓이는 줄 수 */
  face(a, b, y0, y1, { u0 = 0, u1 = 1, lanes = 4, deep = 0.05, pier = 0.03, minor = 0 } = {}) {
    const l = Math.hypot(b[0] - a[0], b[1] - a[1]), t = [(b[0] - a[0]) / l, (b[1] - a[1]) / l], n = [-t[1], t[0]], at = (s, q) => [a[0] + t[0] * s * l + n[0] * q, a[1] + t[1] * s * l + n[1] * q]; this.wall(at(0, -deep), at(1, -deep), y0, y1, 0, u0, u1);
    const post = (s, w, out) => { const h = w / l; this.wall(at(s - h, -deep), at(s - h, out), y0, y1, 5); this.wall(at(s - h, out), at(s + h, out), y0, y1, 5); this.wall(at(s + h, out), at(s + h, -deep), y0, y1, 5); };
    if (pier) for (let i = 0; i <= lanes; i++) post(i / lanes, pier * (i % lanes ? 1 : 1.25), 0.012); if (minor) for (let i = 0; i < lanes; i++) post((i + 0.5) / lanes, minor, -deep * 0.35);
  }
  /** 두 단 처마돌림 */
  cornice(pts, y, out = 0.05, h = 0.9) { const g = (k) => grow(pts, k); this.prism(g(out * 0.45), y - h * 1.7, y - h, 2, null); this.prism(g(out), y - h, y, 2); }
  cone(x, z, r, y0, y1, n, part = 7, r1 = 0) { for (let i = 0; i < n; i++) { const a = (i / n) * 2 * PI + PI / n, b = ((i + 1) / n) * 2 * PI + PI / n, m = (a + b) / 2, s = (r - r1) * this.R / (y1 - y0), q = Math.hypot(1, s); this.quad([[x + Math.sin(a) * r, y0, z + Math.cos(a) * r], [x + Math.sin(b) * r, y0, z + Math.cos(b) * r], [x + Math.sin(b) * r1, y1, z + Math.cos(b) * r1], [x + Math.sin(a) * r1, y1, z + Math.cos(a) * r1]], [Math.sin(m) / q, s / q, Math.cos(m) / q], [[0, 0], [1, 0], [1, 1], [0, 1]], part); } if (r1 > 0.01) this.lid(ngon(n, r1).map((p) => [p[0] + x, p[1] + z]), y1, 1, part === 8 ? 8 : 3); }
  neck(r) { this.box(0, 0, r, r, D - 0.05, H0 + 3.2, 6, null, null); }
  bake() { const g = new T.BufferGeometry(); g.setAttribute('position', new T.Float32BufferAttribute(this.P, 3)); g.setAttribute('normal', new T.Float32BufferAttribute(this.N, 3)); g.setAttribute('aPart', new T.Float32BufferAttribute(this.U, 3)); g.setAttribute('aK', new T.Float32BufferAttribute(this.K, 1)); g.setIndex(this.I); return g; }
}
const ngon = (n, r, start = -PI / 4) => Array.from({ length: n }, (_, i) => [Math.sin(start + (i / n) * 2 * PI) * r, Math.cos(start + (i / n) * 2 * PI) * r]);
const grow = (pts, k) => pts.map(([x, z]) => { const l = Math.hypot(x, z) || 1; return [x + (x / l) * k * 1.3, z + (z / l) * k * 1.3]; });
const quarter = (list, r) => { const out = []; for (let q = 0; q < 4; q++) for (let [x, z] of list) { for (let i = 0; i < q; i++) [x, z] = [z, -x]; out.push([x * r, z * r]); } return out; };
const rect = (w, d) => [[-w, d], [w, d], [w, -d], [-w, -d]], lerp = (a, b, x) => a + (b - a) * x;

// ── Beat: 넓고 묵직한 계단식. 위로 갈수록 크게 물러난다. ──
function beat(c, q) {
  const cuts = [2 + Math.floor(q[0] * 2), 5 + Math.floor(q[1] * 3), 10 + Math.floor(q[2] * 3)], size = [0.60, 0.77, 0.94, 1.13], f = 0.70 + 0.08 * q[3], notch = q[4] < 0.6, r = (k) => size[cuts.filter((x) => k >= x).length] + (k === 15 ? 0.05 : 0);
  for (let k = 0; k < 16; k++) { c.k = k; const s = r(k), pts = quarter(notch ? [[-f, 1], [f, 1], [f, 0.86], [0.86, 0.86], [0.86, f]].slice(0, 4) : [[-f, 1], [f, 1]], s), n = notch ? 4 : 2;
    pts.forEach((a, i) => { const b = pts[(i + 1) % pts.length]; i % n === 0 ? c.face(a, b, 0, D, { deep: 0.075, pier: 0.046, minor: 0.013 }) : c.wall(a, b, 0, D, 1); }); c.lid(pts, 0, -1, 4); c.lid(pts, D, 1, 3); c.cornice(pts, D, 0.03, 0.8); if (k && r(k - 1) < s - 0.05) { c.cornice(pts, D + 0.6, 0.07, 1.5); for (const [x, z] of [[1, 1], [1, -1], [-1, 1], [-1, -1]]) { const p = s * 0.74; c.box(x * p, z * p, 0.075, 0.075, D, D + 4.5, 5); c.box(x * p, z * p, 0.045, 0.045, D + 4.5, D + 6.5, 5); } } c.neck(s * 0.5); }
  c.k = 0; const s = r(0); let y = D; const tiers = q[5] < 0.5 ? [[0.78, 4], [0.56, 4], [0.34, 5]] : [[0.72, 7], [0.40, 6]]; for (const [w, h] of tiers) { const p = quarter([[-0.6, 1], [0.6, 1], [1, 0.6]].slice(0, 2), s * w); c.prism(p, y, y + h, 7); for (const x of [-0.5, 0, 0.5]) for (const z of [1, -1]) c.box(x * s * w, z * s * w, 0.03, 0.03, y, y + h + 0.8, 5); y += h; } c.cone(0, 0, s * 0.17, y, y + 5, 4, 7, s * 0.05); c.cone(0, 0, 0.035, y + 5, y + 19, 6, 7, 0.008); return { top: y + 19 - H0, front: s * 1.06, fold: PI / 2 };
}
// ── Chords: 여럿이 하나로. 세 기둥이 층마다 다리로 이어져 있다. ──
function chords(c, q) {
  const cut = 2 + Math.floor(q[0] * 3), mid = q[1] < 0.5, oct = q[2] < 0.5, x0 = 0.75, w0 = 0.245, w1 = 0.27, out = (cx, w, d, e) => { const k = oct ? 0.09 : 0; return k ? [[cx - w + k, d], [cx + w - k, d], [cx + w, d - k], [cx + w, -d + k], [cx + w - k, -d], [cx - w + k, -d], [cx - w, -d + k], [cx - w, d - k]] : [[cx - w, d], [cx + w, d], [cx + w, -d], [cx - w, -d]]; };
  const shaft = (cx, w, d, u0, u1, lanes, y1 = D) => { const p = out(cx, w, d), n = p.length, back = n / 2; p.forEach((a, i) => { const b = p[(i + 1) % n]; if (i === 0) c.face(a, b, 0, y1, { u0, u1, lanes, deep: 0.045, pier: 0.028 }); else if (i === back) c.face(a, b, 0, y1, { u0: 1 - u1, u1: 1 - u0, lanes, deep: 0.045, pier: 0.028 }); else if (Math.abs(b[1] - a[1]) > 0.2) { const outer = Math.abs(cx) > 0.1, lane = cx < 0 ? [0, 0.25] : [0.75, 1]; outer ? c.face(a, b, 0, y1, { u0: lane[0], u1: lane[1], lanes: 1, deep: 0.045, pier: 0.028 }) : c.wall(a, b, 0, y1, 1); } else c.wall(a, b, 0, y1, 1); }); c.lid(p, 0, -1, 4); c.lid(p, y1, 1, 3); };
  // 세 기둥의 키가 다르다. 사이로 하늘이 보이고, 두 덩이마다 다리가 잇는다
  const order = mid ? [cut + 1, 0, cut + 3] : [0, cut + 2, cut - 1], X = [-x0, 0, x0], W = [w0, w1, w0], Dp = [0.44, 0.52, 0.44], lane = [[0, 0.25, 1], [0.25, 0.75, 2], [0.75, 1, 1]], tip = (i, y) => { c.box(X[i], 0, W[i] * 1.12, Dp[i] * 1.08, y, y + 1.3, 2); c.box(X[i], 0, W[i] * 0.55, Dp[i] * 0.5, y + 1.3, y + 5, 7); c.box(X[i], 0, 0.02, 0.02, y + 5, y + 11, 5); };
  for (let k = 0; k < 16; k++) { c.k = k; const up = [0, 1, 2].filter((i) => k >= order[i]); for (const i of up) { const whole = up.length === 1; shaft(X[i], W[i], Dp[i], whole ? 0 : lane[i][0], whole ? 1 : lane[i][1], whole ? 2 : lane[i][2]); c.box(X[i], 0, W[i] + 0.03, Dp[i] + 0.03, D - 0.9, D, 2); if (k === order[i] && k) tip(i, D); }
    if (up.length > 1) for (const i of [0, 1]) if (up.includes(i) && up.includes(i + 1) || (up.length === 2 && !up.includes(1) && i === 0)) { const a = up.includes(1) ? X[i] + W[i] : -x0 + w0, b = up.includes(1) ? X[i + 1] - W[i + 1] : x0 - w0; if (k % 2 === 0) { c.box((a + b) / 2, 0, (b - a) / 2, 0.20, D - 4.2, D - 0.6, 9); c.box((a + b) / 2, 0, (b - a) / 2, 0.24, D - 0.9, D, 2); } }
    for (const i of up) c.box(X[i], 0, W[i] * 0.6, 0.24, D - 0.05, H0 + 3.2, 6, null, null); }
  c.k = 0; tip(order.indexOf(0), D); return { top: 10, front: 0.60, fold: PI };
}
// ── Melody: 가장 가늘고 높다. 덩이마다 조금씩 돌아간 나선. ──
function melody(c, q) {
  const tw = (q[0] < 0.5 ? -1 : 1) * lerp(0.13, 0.21, q[1]), star = q[2] < 0.4, base = lerp(0.80, 0.88, q[3]), r = (k) => lerp(0.52, base, (k / 15) ** 0.8), f = star ? 0.62 : 0.80, plan = star ? [[-f, 0.86], [f, 0.86], [1, 1]] : [[-f, 1], [f, 1], [0.945, 0.945]];
  for (let k = 0; k < 16; k++) { c.k = k; const s = r(k); for (let h = 0; h < 2; h++) { c.spin = tw * (k + 0.75 - h * 0.5); const y0 = h ? D * 0.5 : 0, y1 = h ? D : D * 0.5, p = quarter(plan, s); p.forEach((a, i) => { const b = p[(i + 1) % p.length]; if (i % 3) return c.wall(a, b, y0, y1, 5); const o = c.U.length; c.face(a, b, y0, y1, { deep: 0.035, pier: 0.020 }); for (let j = o; j < c.U.length; j += 3) if (c.U[j + 2] === 0) c.U[j + 1] = (c.U[j + 1] + h) * 0.5; }); c.prism(grow(p, 0.028), y1 - 0.75, y1, 2); } c.spin = tw * (k + 0.5); c.neck(s * 0.55); }
  c.k = 0; let y = D; for (let j = 0; j < 4; j++) { c.spin = -tw * (j + 0.5) * 1.6; const s = r(0) * (0.80 - j * 0.17), p = quarter(plan, s); c.prism(p, y, y + 3.4, 7); y += 3.4; } c.cone(0, 0, r(0) * 0.20, y, y + 13, 4, 7, 0.01); c.spin = 0; return { top: y + 13 - H0, front: r(0) * 1.16, fold: PI / 2, square: -tw * 15.5 };
}
// ── Sound: 둥근 기둥. 가운데가 부풀고, 창은 가로띠다. ──
function sound(c, q) {
  const n = [8, 24, 24, 16][Math.floor(q[0] * 4)], swell = lerp(0.12, 0.27, q[1]), where = lerp(0.42, 0.72, q[2]), r = (k) => { const x = (k + 0.5) / 16, d = (x - where) / (x < where ? where : 1.15 - where); return 0.70 + swell * (1 - d * d); }, fins = q[3] < 0.35;
  for (let k = 0; k < 16; k++) { c.k = k; const s = r(k), p = ngon(n, s), e = n / 4; p.forEach((a, i) => { const j = i % e; c.wall(a, p[(i + 1) % n], 0, D, 0, j / e, (j + 1) / e); }); for (const y of [0, D * 0.25, D * 0.5, D * 0.75, D]) { const m = y === 0 || y === D; c.prism(ngon(n, s + (m ? 0.075 : 0.042)), Math.max(0, y - (m ? 0.9 : 0.42)), y === 0 ? 0.6 : y + (m ? 0 : 0.42), 2); } if (fins) for (let i = 0; i < 8; i++) { const a = (i / 8) * 2 * PI; c.spin = a; c.box(0, s + 0.05, 0.022, 0.07, 0, D, 5, null, null); c.spin = 0; } c.neck(s * 0.52); }
  c.k = 0; const s = r(0); let y = D; if (q[4] < 0.5) { c.prism(ngon(n, s * 0.9), y, y + 2, 7); y += 2; let a = s * 0.84; for (let j = 0; j < 4; j++) { const b = s * 0.84 * Math.cos(((j + 1) / 4.3) * PI / 2), h = s * c.R * 0.62 * (Math.sin(((j + 1) / 4.3) * PI / 2) - Math.sin((j / 4.3) * PI / 2)); for (let i = 0; i < 1; i++) c.cone(0, 0, a, y, y + h, 24, 7, b); y += h; a = b; } c.cone(0, 0, 0.04, y, y + 9, 6, 7, 0.01); y += 9; } else { for (const [w, h] of [[1.16, 2.4], [0.70, 4], [0.92, 2], [0.40, 3]]) { c.prism(ngon(24, s * w), y, y + h, 7); y += h; } c.cone(s * 0.2, 0, 0.022, y, y + 9, 6, 7, 0.01); c.cone(-s * 0.16, 0, 0.022, y, y + 6, 6, 7, 0.01); y += 9; } return { top: y - H0, front: s * 1.14, fold: PI / 2, square: -PI / n };
}
// ── Story: 들쭉날쭉 쌓인 상자. 군데군데 열린 층과 옥상 정원. 곡의 구간처럼. ──
function story(c, q) {
  let r = q[0] * 97; const rnd = () => (r = (r * 16.807 + 0.317) % 1); const slide = new Float32Array(16); let k = 0, last = 0.8;
  const tree = (x, z, y, s) => { c.cone(x, z, 0.018, y, y + 1.4 * s, 4, 5, 0.018); c.cone(x, z, 0.09 * s, y + 1.0 * s, y + 4.2 * s, 6, 8, 0.03); };
  while (k < 16) { const n = Math.min(16 - k, 2 + Math.floor(rnd() * 3)); let w = lerp(0.60, 1.0, rnd()); if (Math.abs(w - last) < 0.14) w = w > 0.8 ? w - 0.22 : w + 0.22; last = w; const d = lerp(0.62, 0.95, rnd()), dx = k + n >= 16 ? 0 : (rnd() - 0.5) * 0.44;
    for (let j = 0; j < n; j++, k++) { c.k = k; slide[k] = dx; const p = rect(w, d), open = j === 0 && k > 0 && rnd() < 0.62, y1 = open ? D * 0.60 : D; p.forEach((a, i) => c.face(a, p[(i + 1) % 4], 0, y1, { deep: 0.06, pier: 0.022 })); c.lid(p, 0, -1, 4); c.lid(p, y1, 1, 3); c.prism(rect(w + 0.025, d + 0.025), y1 - 0.8, y1 + 0.5, 2);
      if (open) { c.box(0, 0, w * 0.52, d * 0.52, y1, D, 9); for (const x of [-1, 0, 1]) for (const z of [-1, 1]) c.box(x * w * 0.9, z * d * 0.9, 0.028, 0.028, y1, D, 5, null, null); c.prism(rect(w * 0.98, d * 0.98), D - 0.8, D, 2); for (let t = 0; t < 5; t++) tree(lerp(-0.8, 0.8, (t + rnd() * 0.6) / 5) * w, (t % 2 ? -1 : 1) * d * 0.78, y1 + 0.4, 0.8 + 0.4 * rnd()); }
      else if (j === 0 && k > 0) for (let t = 0; t < 4; t++) tree(lerp(-0.85, 0.85, rnd()) * w, d * 0.82 * (rnd() < 0.5 ? -1 : 1), D, 0.9 + 0.5 * rnd()); c.neck(0.42); } }
  c.k = 0; const p = lerp(0.3, 0.5, rnd()); c.box(-0.2, 0, p, 0.36, D, D + 5.5, 7); c.box(-0.2, 0, p + 0.04, 0.40, D + 5.5, D + 6.4, 2); c.cone(0.42, -0.2, 0.15, D + 3, D + 8, 10, 7, 0.15); for (const x of [0.32, 0.52]) c.box(x, -0.2, 0.015, 0.015, D, D + 3, 5); for (let t = 0; t < 5; t++) tree(lerp(-0.5, 0.5, rnd()), 0.55, D, 1.1); c.cone(-0.42, 0, 0.025, D + 6, D + 17, 6, 7, 0.01); return { top: 16, front: 0.92, fold: PI, slide };
}
const WHO = [beat, chords, melody, sound, story];
/** 덩이마다 축에서 가장 먼 벽까지. 드론이 비켜 갈 때 쓴다. 덩이가 박마다 조금 부풀고 밀려나는 몫도 넣는다 */
const radii = (c, slide) => { const r = new Float32Array(16); for (let i = 0; i < c.K.length; i++) { const k = c.K[i]; if (c.P[i * 3 + 1] < 17) r[k] = Math.max(r[k], Math.hypot(c.P[i * 3], c.P[i * 3 + 2])); } return Array.from(r, (x, k) => x * 1.04 + (slide ? Math.abs(slide[k]) * c.R : 0)); };
/** i번째 마천루를 짓는다. q = 0~1의 씨앗 여섯, R = 절반 너비 */
export function body(i, q, R) { const c = new Clay(); c.R = R; const got = WHO[i](c, q); return { slide: null, square: 0, ...got, geo: c.bake(), tris: c.I.length / 3, rad: radii(c, got.slide) }; }
