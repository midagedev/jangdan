// 마천루 다섯 = 릴 다섯. 한 채는 열여섯 덩이, 한 덩이는 한 박(열여섯째 음표)과 네 층. 켜진 창이 음이다.
import * as T from './lib/three.module.js';
import { U, AIR, G } from './look.js';
import { sheet, LABEL } from './hand.js';
export const NAMES = ['Beat', 'Chords', 'Melody', 'Sound', 'Story'];
const Q = Math.PI / 2, OUT = `layout(location = 0) out vec4 o; layout(location = 1) out vec4 k;`, ease = (x) => 1 - (1 - x) ** 3, clamp = (x) => Math.max(0, Math.min(1, x));
const H0 = 16, GAP = 1.0;           // 덩이 사이의 잘록한 자리
// 평면: 한 면의 절반 너비 f와 모서리의 모양(네 면이 같아 반의반 바퀴마다 맞물린다)
const PLAN = [
  { f: 0.74, cut: [[0.74, 0.86], [0.86, 0.86], [0.86, 0.74]] },                     // 모서리를 계단으로 파냄
  { f: 0.70, cut: [] },                                                             // 넓게 깎은 팔각
  { f: 0.90, cut: [] },                                                             // 날 선 사각
  { f: 0.66, cut: [[0.80, 0.955], [0.90, 0.90], [0.955, 0.80]] },                   // 둥근 모서리
  { f: 0.64, cut: [[0.64, 0.80], [0.80, 0.80], [0.80, 0.64]] },                     // 십자로 깊이 파냄
  { f: 0.52, cut: [[0.86, 0.86]] },                                                 // 별: 면이 물러나고 모서리가 선다
  { f: 0.56, cut: [[0.80, 0.80]] },                                                 // 두 번 깎은 열두각
];
const STEP = [ // 위로 갈수록 물러나는 정도
  (k) => (k < 2 ? 0.70 : k < 6 ? 0.85 : k > 14 ? 1.12 : 1), (k) => (k < 5 ? 0.86 : k > 13 ? 1.1 : 1), (k) => (k < 1 ? 0.6 : k < 4 ? 0.76 : k < 9 ? 0.88 : k > 14 ? 1.14 : 1), (k) => (k > 14 ? 1.1 : 0.94), (k) => (k < 3 ? 0.66 : k < 5 ? 0.83 : k < 11 ? 0.94 : k > 14 ? 1.16 : 1.02),
  (k) => 0.62 + 0.46 * (k / 15), (k) => (k > 13 ? 1.12 : 0.80 + 0.24 * Math.sin((k / 15) * Math.PI)), (k) => (k % 5 === 4 ? 1.06 : 0.90),
];
function chunk(plan, H, R) {
  const P = [], N = [], UVK = [], I = [], quad = (a, b, y0, y1, u0, u1, v0, v1, kind) => { const n = [b[1] - a[1], -(b[0] - a[0])], l = Math.hypot(...n) || 1, o = P.length / 3; for (const [q, y, u, v] of [[a, y0, u0, v0], [b, y0, u1, v0], [b, y1, u1, v1], [a, y1, u0, v1]]) { P.push(q[0], y, q[1]); N.push(-n[0] / l, 0, -n[1] / l); UVK.push(u, v, kind); } I.push(o, o + 1, o + 2, o, o + 2, o + 3); };
  const turn = ([x, z], q) => { for (let i = 0; i < q; i++) [x, z] = [z, -x]; return [x * R, z * R]; }, D = H - GAP;
  const ring = (grow) => { const out = []; for (let q = 0; q < 4; q++) { const c = plan.cut.map(([x, z]) => [x, z]); for (const p of [[-plan.f, 1], [plan.f, 1], ...c]) { const [x, z] = turn(p, q), l = Math.hypot(x, z); out.push([x + (x / l) * grow, z + (z / l) * grow]); } } return out; };
  const n = 2 + plan.cut.length, base = ring(0), wall = (pts, y0, y1, kind, face = -1) => pts.forEach((a, i) => { const b = pts[(i + 1) % pts.length]; quad(a, b, y0, y1, 0, 1, 0, 1, face >= 0 && i % n === 0 ? face : kind); });
  const lid = (pts, y, up, kind) => { const o = P.length / 3; P.push(0, y, 0); N.push(0, up, 0); UVK.push(0.5, 0.5, kind); for (const p of pts) { P.push(p[0], y, p[1]); N.push(0, up, 0); UVK.push(0, 0, kind); } for (let i = 0; i < pts.length; i++) { const a = o + 1 + i, b = o + 1 + ((i + 1) % pts.length); up > 0 ? I.push(o, a, b) : I.push(o, b, a); } };
  wall(base, 0, D, 1, 0);
  // 위아래로 내민 띠. 켜진 음의 빛이 여기에 닿는다.
  const ledge = ring(0.62); for (const [y0, y1] of [[0, 0.55], [D - 0.75, D]]) { wall(ledge, y0, y1, 2); lid(ledge, y1, 1, 3); lid(ledge, y0, -1, 4); }
  // 줄 사이의 기둥
  for (let q = 0; q < 4; q++) for (let i = 0; i <= 4; i++) { const x = -plan.f + (i / 4) * plan.f * 2, w = (i % 4 ? 0.026 : 0.034), c = [[x - w, 1], [x - w, 1.04], [x + w, 1.04], [x + w, 1]].map((p) => turn(p, q)); for (let s = 0; s < 3; s++) quad(c[s], c[s + 1], 0.5, D - 0.7, i / 4, i / 4, 0, 1, 5); }
  // 잘록한 목: 비틀릴 때 여기에서 빛이 샌다
  const neck = ring(0).map(([x, z]) => [x * 0.80, z * 0.80]); wall(neck, D - 0.02, H + 3.2, 6);
  const g = new T.BufferGeometry(); g.setAttribute('position', new T.Float32BufferAttribute(P, 3)); g.setAttribute('normal', new T.Float32BufferAttribute(N, 3)); g.setAttribute('aPart', new T.Float32BufferAttribute(UVK, 3)); g.setIndex(I); return g;
}
const PEAK = [38, 18, 26, 25, 21]; // 꼭대기의 높이
const box = (L, w, h, d, x, y, z, part = 7) => { const g = new T.BoxGeometry(w, h, d); g.translate(x, y + h / 2, z); L.push([g, part]); };
const rod = (L, r0, r1, h, n, y, part = 7, x = 0, z = 0, turn = 0) => { const g = new T.CylinderGeometry(r1, r0, h, n); g.rotateY(turn); g.translate(x, y + h / 2, z); L.push([g.toNonIndexed(), part]); const p = L.at(-1)[0]; if (n < 9) p.computeVertexNormals(); };
function crown(i, R) { // 꼭대기: 건축만. 장식은 없다.
  const L = [];
  if (i === 0) { box(L, R * 1.05, 5, R * 1.05, 0, 0, 0); box(L, R * 0.72, 5, R * 0.72, 0, 5, 0); box(L, R * 0.4, 6, R * 0.4, 0, 10, 0); rod(L, 0.5, 0.2, 22, 6, 16); }
  if (i === 1) { rod(L, R * 0.92, R * 0.92, 2.4, 8, 0, 7, 0, 0, Math.PI / 8); for (const s of [-1, 1]) box(L, R * 0.16, 15, R * 1.05, s * R * 0.5, 2.4, 0); box(L, R * 0.84, 8, R * 0.62, 0, 2.4, 0); }
  if (i === 2) { box(L, R * 0.95, 6, R * 0.95, 0, 0, 0); rod(L, R * 0.52, R * 0.12, 11, 4, 6, 7, 0, 0, Math.PI / 4); rod(L, 0.6, 0.12, 9, 6, 17); }
  if (i === 3) { rod(L, R * 0.92, R * 0.92, 4, 20, 0); rod(L, R * 0.7, R * 0.7, 6, 20, 4); rod(L, R * 0.45, R * 0.45, 3, 20, 10); rod(L, 0.35, 0.2, 12, 6, 13, 7, R * 0.25); rod(L, 0.35, 0.2, 8, 6, 13, 7, -R * 0.2, 1); }
  if (i === 4) { const s = new T.BoxGeometry(R * 1.0, 18, R * 1.0), p = s.attributes.position; for (let k = 0; k < p.count; k++) if (p.getY(k) > 0) p.setY(k, 9 - (p.getX(k) / R + 0.5) * 11); s.computeVertexNormals(); s.translate(0, 9, 0); L.push([s, 7]); rod(L, 0.45, 0.15, 7, 6, 14, 7, -R * 0.36); }
  let n = 0; const gs = L.map(([g, part]) => { g = g.index ? g.toNonIndexed() : g; n += g.attributes.position.count; return [g, part]; }), P = new Float32Array(n * 3), N = new Float32Array(n * 3), K = new Float32Array(n * 3); let o = 0;
  gs.forEach(([g, part], j) => { P.set(g.attributes.position.array, o * 3); N.set(g.attributes.normal.array, o * 3); for (let v = 0; v < g.attributes.position.count; v++) K.set([j * 0.13, 0, part], (o + v) * 3); o += g.attributes.position.count; });
  const g = new T.BufferGeometry(); g.setAttribute('position', new T.BufferAttribute(P, 3)); g.setAttribute('normal', new T.BufferAttribute(N, 3)); g.setAttribute('aPart', new T.BufferAttribute(K, 3)); return g;
}
function sign(name) {
  const [c, g] = sheet(512, 184), draw = () => { g.clearRect(0, 0, 512, 184); g.font = `128px ${LABEL}`; g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillStyle = '#000'; for (let x = 60; x < 460; x += 56) g.fillRect(x, 132, 7, 52); g.fillRect(30, 146, 452, 7); const w = g.measureText(name.toUpperCase()).width, s = Math.min(1, 492 / w); g.translate(256, 78); g.scale(s, 1); g.lineJoin = 'round'; g.lineWidth = 11; g.strokeStyle = '#000'; g.strokeText(name.toUpperCase(), 0, 0); g.fillStyle = '#fff'; g.fillText(name.toUpperCase(), 0, 0); }; draw();
  const t = new T.CanvasTexture(c); t.generateMipmaps = true; t.minFilter = T.LinearMipmapLinearFilter; t.anisotropy = 4; t.colorSpace = T.NoColorSpace; return { t };
}
const FRAG = /* glsl */`${AIR}
uniform sampler2D uPat; uniform float uTower, uSpinT, uHush; in vec3 vW, vN, vPart; flat in vec4 vS; flat in vec2 vK; ${OUT}
// vS = 비틀림, 맞물림의 번쩍임, 지금 박, 켜짐. vK = 몇째 덩이, 씨앗
void main(){
  int T0 = int(uTower); float part = floor(vPart.z + 0.5), b = texture(uBrush, vec2(vW.x + vW.z, vW.y) * 0.013).r, dist = length(vW - cameraPosition); vec3 n = normalize(vN), C = uLight[T0], hotC = vec3(1.0, 0.955, 0.80);
  float nl = dot(n, normalize(vec3(-0.42, 0.30, 0.86))) + (b - 0.5) * 0.10; vec3 wall = nl > 0.52 ? uFace[0] : nl > 0.12 ? mix(uFace[0], uFace[1], 0.62) : uFace[1]; wall = mix(wall, wall * (0.8 + C * 0.4), 0.55);
  wall = mix(wall, nl > 0.52 ? mix(uWarm[0], uWarm[1], 0.22) * 0.92 : uWarm[0] * (nl > 0.12 ? 0.74 : 0.60), uHot * 0.80); wall = dusk(wall); float lineW = clamp(84.0 / dist, 0.22, 1.0), id = vK.y; vec3 c = wall; float spin = vS.x, on = vS.w;
  float lane = clamp(floor(vPart.x * 4.0), 0.0, 3.0), note = texelFetch(uPat, ivec2(T0 * 4 + int(lane), int(vK.x)), 0).r * on;
  float seam = step(0.02, spin);
  if(part < 0.5){
    vec2 q = vPart.xy * vec2(16.0, 5.0), cell = floor(q), f = fract(q), aa = fwidth(q) * 0.7; float r = h1(cell + vec2(vK.x * 17.0 + uTower * 5.0, n.x > 0.6 ? 9.0 : 2.0));
    vec2 m = smoothstep(vec2(0.10, 0.20) - aa, vec2(0.10, 0.20) + aa, f) * smoothstep(vec2(0.90, 0.88) + aa, vec2(0.90, 0.88) - aa, f); float win = m.x * m.y;
    vec3 glass = mix(uSky[0], uFace[1], 0.55) * 0.72; float sheen = step(0.5, fract((vPart.x * 1.1 + vPart.y * 0.35 + vK.x * 0.31) * 0.8)); glass = mix(glass, uSky[2], 0.10 + 0.10 * sheen); glass = mix(glass, uWarm[2], uHot * 0.18 * (1.0 + sheen));
    float lit = 0.0; vec3 l = C;
    if(note > 0.5) lit = step(0.05, r); else if(note > 0.0) lit = step(abs(cell.y - 2.0), 0.1) * 0.82; else lit = step(r, 0.045 * on) * 0.42;
    l = mix(C, uLight[1], 0.22 * fract(r * 31.0)) * (0.90 + 0.14 * fract(r * 53.0));
    // 돌 때: 창이 저마다 뒤섞인다
    if(spin > 0.01){ float k = floor(uSpinT * 15.0), rr = h1(cell * vec2(1.0, 3.0) + vec2(vK.x * 7.0 + k, uTower * 3.0 + k * 0.5)); float grp = h1(vec2(lane + k, vK.x + uTower * 9.0)); lit = max(lit, step(rr, 0.72) * step(grp, 0.55)); l = uLight[int(floor(grp * 1.8 * 5.0)) % 5]; }
    float now = vS.z; l = mix(l, mix(hotC, uLight[1], 0.38 * vS.y), clamp(now * 0.85 + vS.y, 0.0, 1.0)); lit = max(lit, vS.y * step(r, 0.8)); glass = mix(glass, C, now * 0.16);
    // 사람과 커튼: 가까이 가면 창마다 다르다
    float blind = step(1.0 - 0.45 * fract(r * 71.0), f.y) * step(0.55, fract(r * 19.0)); l *= 1.0 - 0.17 * blind;
    c = mix(wall * 0.80, mix(glass, l, lit), win); if(win > 0.5) id = fract(id + 0.011 * mod(cell.x + cell.y, 2.0));
  } else if(part < 1.5){ c = wall * 0.94; }
  else if(part > 2.5 && part < 3.5 && uSnow > 0.01) c = mix(wall, mix(uSky[2], vec3(0.88, 0.93, 0.97), 0.75), uSnow * (1.0 - 0.6 * uHot));
  else if(part < 5.5){ c = wall * (part > 3.5 && part < 4.5 ? 0.6 : part > 2.5 && part < 3.5 ? 1.15 : 1.08); if(part < 2.5 || part > 4.5) c = mix(c, C, (note > 0.5 ? 0.26 : 0.0) + 0.30 * vS.z + vS.y * 0.5); if(part < 2.5) c = mix(c, mix(uLight[0], uLight[1], 0.6), 0.42 * spin * step(vPart.y, 1.0)); id = fract(id + 0.04); }
  else if(part < 6.5){ float hot = max(seam, vS.y); vec3 g = mix(mix(uLight[0], uLight[1], 0.55), hotC, 0.55); c = mix(uFace[1] * 0.45, mix(g, C, 0.12), hot); id = fract(id + 0.09); }
  else { c = n.y > 0.7 ? mix(uFace[2], uFace[0], 0.3) : wall; c = mix(c, mix(uSky[2], vec3(0.88, 0.93, 0.97), 0.75), uSnow * step(0.7, n.y)); c = mix(c, uWarm[2], uHot * 0.7 * step(0.7, n.y)); id = fract(id + vPart.x + 0.3); }
  c *= mix(0.62, 1.0, max(on, max(spin, vS.y))); c *= 1.0 - 0.66 * uHush;
  // 아래에서 올라오는 거리의 불빛
  float g = 1.0 - (vW.y - GY) / 62.0 + (b - 0.5) * 0.35, pw = power(vec2(vW.x, vW.z) , 0.0).x; if(part != 0.0 || g > 0.0) c = mix(c, mix(uLight[0], uLight[1], 0.35), pw * (0.10 * step(0.0, g) + 0.14 * step(0.45, g)));
  o = vec4(air(c, vW), 1.0); vec3 vn = normalize(mat3(viewMatrix) * n); k = vec4(vn.xy * 0.5 + 0.5, id, lineW);
}`;

export function towers(scene, spots, still) {
  const pat = new T.DataTexture(new Float32Array(20 * 16), 20, 16, T.RedFormat, T.FloatType); pat.needsUpdate = true; const spinT = { value: 0 };
  const all = spots.map((s, i) => {
    const H = s.H, R = s.w / 2, st = new T.InstancedBufferAttribute(new Float32Array(64), 4).setUsage(T.DynamicDrawUsage), mk = new T.InstancedBufferAttribute(new Float32Array(48), 3); for (let k = 0; k < 16; k++) mk.setXYZ(k, k, (i * 0.171 + k * 0.053 + 0.07) % 1, k ? Math.min(1, STEP[i](k - 1) / STEP[i](k)) : 0.4);
    const geos = PLAN.map((p) => { const g = chunk(p, H0, R); g.setAttribute('aS', st); g.setAttribute('aK', mk); return g; }), ta = new T.InstancedBufferAttribute(new Float32Array([0, 0, 0, 1]), 4), tk = new T.InstancedBufferAttribute(new Float32Array([0, (i * 0.31 + 0.2) % 1, 1]), 3), tops = [0, 1, 2, 3, 4].map((j) => { const g = crown(j, R * 1.5); g.setAttribute('aS', ta); g.setAttribute('aK', tk); return g; });
    const mat = new T.ShaderMaterial({ glslVersion: T.GLSL3, uniforms: { ...U, uPat: { value: pat }, uTower: { value: i }, uSpinT: spinT, uHush: { value: 0 } }, vertexShader: /* glsl */`in vec3 aPart; in vec4 aS; in vec3 aK; out vec3 vW, vN, vPart; flat out vec4 vS; flat out vec2 vK; void main(){ vec3 P = position; if(aPart.z > 5.5 && aPart.z < 6.5) P.xz *= aK.z; vec4 w = instanceMatrix * vec4(P, 1.0); vW = w.xyz; vN = mat3(instanceMatrix) * normal; vPart = aPart; vS = aS; vK = aK.xy; gl_Position = projectionMatrix * viewMatrix * w; }`, fragmentShader: FRAG, side: T.DoubleSide });
    const mesh = new T.InstancedMesh(geos[i], mat, 16); mesh.frustumCulled = false; scene.add(mesh);
    const top = new T.InstancedMesh(tops[i], mat, 1); top.frustumCulled = false; scene.add(top);
    const sg = sign(NAMES[i]), sw = s.sign, sm = new T.ShaderMaterial({ glslVersion: T.GLSL3, side: T.DoubleSide, uniforms: { ...U, uMap: { value: sg.t }, uOn: { value: 1 }, uTower: { value: i } }, vertexShader: `out vec2 q; out vec3 vW; void main(){ q = uv; vec4 w = modelMatrix * vec4(position, 1.0); vW = w.xyz; gl_Position = projectionMatrix * viewMatrix * w; }`,
      fragmentShader: /* glsl */`${AIR} uniform sampler2D uMap; uniform float uOn, uTower; in vec2 q; in vec3 vW; ${OUT} void main(){ vec4 t = texture(uMap, q); if(t.a < 0.5) discard; vec3 C = mix(uLight[int(uTower)], vec3(1.0, 0.95, 0.82), 0.45); vec3 c = mix(uFace[1] * 0.35, mix(uFace[0], C, uOn), step(0.5, t.r)); o = vec4(c, 1.0); k = vec4(0.5, 0.5, 0.71, 0.0); }` });
    const board = new T.Mesh(new T.PlaneGeometry(sw, sw * 0.359), sm); board.renderOrder = 3; scene.add(board);
    return { ...s, i, R, H, geos, tops, mk, ta, plan: i, step: i, topk: i, w: 1, to: null, slim: 1, mat, sink: 0, rise: 1, mesh, top, st, board, sm, ch: Array.from({ length: 16 }, () => ({ a: 0, w: 0, amt: 0, flash: 0, on: 1, mode: 0, stop: 0, from: 0, to: 0, t0: 0, began: 0 })), now: -1, on: 1, next: null };
  });
  const m4 = new T.Matrix4(), q4 = new T.Quaternion(), P = new T.Vector3(), S = new T.Vector3(), up = new T.Vector3(0, 1, 0);
  const row = (i, k, B) => { for (let c = 0; c < 4; c++) pat.image.data[k * 20 + i * 4 + c] = B[k * 4 + c]; pat.needsUpdate = true; };
  const neck = (a) => { for (let k = 1; k < 16; k++) a.mk.setZ(k, Math.min(1, STEP[a.step](k - 1) / STEP[a.step](k))); a.mk.needsUpdate = true; };
  return { all, pat, order: 0,
    /** 새 모양으로: 도는 동안 허리를 졸랐다가 다른 건물이 되어 펴진다. v = { plan, step, top, h, w } */
    shape(i, v, at, now = false) { const a = all[i]; a.to = { ...v, h: Math.min(v.h, (292 - PEAK[v.top]) / 16) }; a.toAt = at; if (now) { this.wear(a); a.H = a.to.h; a.w = a.to.w; a.to = null; } },
    wear(a) { const v = a.to; a.plan = v.plan; a.step = v.step; a.topk = v.top; a.mesh.geometry = a.geos[v.plan]; a.top.geometry = a.tops[v.top]; neck(a); },
    set(i, B) { for (let k = 0; k < 16; k++) row(i, k, B); },
    dark(i) { for (const c of all[i].ch) c.on = 0; all[i].on = 0; },
    /** 비틀기: 위에서 아래로 물결처럼 번진다. */
    spin(i, t, lag = 0) { all[i].ch.forEach((c, k) => { c.mode = 1; c.began = t + lag + k * 0.032; const pack = Math.floor((k + i) / 3); c.dir = (pack + i) % 2 ? 1 : -1; c.speed = 3.4 + 2.4 * Math.abs(Math.sin(k * 1.7 + i * 2.1)); }); all[i].spun = t + lag; },
    /** 맞물리기: at에 마지막 덩이가 맞는다. 위에서 아래로 착착. */
    land(i, at, B, span = 0.62) { const a = all[i]; a.next = B; a.at = at; a.ch.forEach((c, k) => { c.stop = at - (span * (15 - k)) / 15; }); },
    /** 터짐: 다섯 채의 창이 위에서 아래로 한꺼번에 켜진다. */
    flare(t) { this.flareAt = t; },
    update(dt, t, playing) {
      spinT.value = t; let hit = 0;
      for (const a of all) {
        if (a.to) { const v = a.to; if (t < a.toAt) {} else if (a.plan !== v.plan || a.step !== v.step || a.topk !== v.top) { a.slim += (0.30 - a.slim) * Math.min(1, dt * 11); if (a.slim < 0.40) this.wear(a); } else { a.slim += (1 - a.slim) * Math.min(1, dt * 6); a.H += (v.h - a.H) * Math.min(1, dt * 5); a.w += (v.w - a.w) * Math.min(1, dt * 5); if (Math.abs(a.slim - 1) + Math.abs(a.H - v.h) < 0.004) { a.slim = 1; a.H = v.h; a.w = v.w; a.to = null; } } }
        let y = G - a.sink * 17.5 * a.H; const wd = a.w * a.slim, hy = a.H / H0; const M = [], H = a.H;
        for (let k = 15; k >= 0; k--) { const c = a.ch[k];
          if (c.mode === 1 && t >= c.began) { c.on = 0; c.amt += (1 - c.amt) * Math.min(1, dt * 5); c.w += (c.dir * c.speed - c.w) * Math.min(1, dt * 3.2); c.a += c.w * dt; if (c.stop && t > c.stop - 0.30) { c.mode = 2; c.from = c.a; c.t0 = t; const d = c.dir; c.to = d > 0 ? Math.ceil((c.a + 0.5) / Q) * Q : Math.floor((c.a - 0.5) / Q) * Q; } }
          if (c.mode === 2) { const x = clamp((t - c.t0) / Math.max(0.05, c.stop - c.t0)); c.a = c.from + (c.to - c.from) * (x < 1 ? x * x * (2.35 - 1.35 * x) : 1); c.amt = 1 - x ** 6; if (x >= 1) { c.mode = 3; c.t0 = t; c.flash = 1; c.on = 1; c.stop = 0; c.amt = 0; c.w = 0; if (a.next) row(a.i, k, a.next); hit++; } }
          if (c.mode === 3) { const x = t - c.t0; c.a = c.to + c.dir * 0.10 * Math.exp(-x * 13) * Math.sin(x * 40); if (x > 0.5) { c.mode = 0; c.a = 0; } }
          c.flash *= Math.exp(-dt * 6.5); { const x = t - (this.flareAt ?? -99) - [k * 0.03, (15 - k) * 0.03, Math.abs(k - 7.5) * 0.055, a.i * 0.09 + k * 0.012, Math.abs(a.i - 2) * 0.16 + (15 - k) * 0.012][this.order]; if (x >= 0 && x < 1.6) c.flash = Math.max(c.flash, 1 - (x / 1.6) ** 2); } const gone = c.amt * 2.3; y += gone; M[k] = y; y += H; }
        const bend = (k) => Math.sin(t * 3.1 + k * 0.42 + a.i * 1.9) * 3.4 * a.ch[k].amt * (1 - k / 17) * a.R / 14; for (let k = 0; k < 16; k++) { const c = a.ch[k], beat = playing && a.on && a.now >= 0 ? Math.max(0, 1 - ((a.now - k + 16) % 16) / 1.6) : 0, f = STEP[a.step](k) * wd * (1 + 0.03 * beat + 0.05 * c.flash); q4.setFromAxisAngle(up, a.turn + c.a); m4.compose(P.set(a.x + bend(k), M[k], a.z), q4, S.set(f, hy, f)); a.mesh.setMatrixAt(k, m4); a.st.setXYZW(k, c.amt, c.flash, beat, c.on); }
        a.mesh.instanceMatrix.needsUpdate = a.st.needsUpdate = true; a.y = y; if (a.spun && t >= a.spun) { a.on = 0; a.spun = 0; } if (!a.on && a.ch.every((c) => c.on)) a.on = 1;
        q4.setFromAxisAngle(up, a.turn + a.ch[0].a); m4.compose(P.set(a.x + bend(0), y - 0.6, a.z), q4, S.set(STEP[a.step](0) * wd, 1, STEP[a.step](0) * wd)); a.top.setMatrixAt(0, m4); a.top.instanceMatrix.needsUpdate = true; const ts = a.top.geometry.attributes.aS; ts.setXYZW(0, 0, a.ch[0].flash, 0, a.on); ts.needsUpdate = true;
        const f = a.R * STEP[a.step](0) * wd * [1.12, 1.42, 1.12, 1.42, 1.12][a.topk] + 1.2; a.board.position.set(a.x + bend(0) + Math.sin(a.look) * f, y + a.sign * 0.176, a.z + Math.cos(a.look) * f); a.board.rotation.set(-0.12, a.look, 0, 'YXZ'); a.board.visible = a.sink < 0.9; a.sm.uniforms.uOn.value = a.on ? 1 : 0.28;
      }
      return hit;
    } };
}
