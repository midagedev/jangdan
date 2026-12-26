// 모양을 모아 한 덩어리로 굽는다. 꼭짓점마다 색·선·그늘을 적으므로 방 전체가 그리기 몇 번으로 끝난다.
import * as T from '../lib/three.module.js';
import { cel } from './ink.js';

const V = T.Vector3; let ids = 0;
/** 서로 이웃한 물건끼리 번호가 멀리 떨어지게 황금비로 나눈다. */
export const nextId = () => (ids++ * 0.61803398875 + 0.13) % 1 * 0.98 + 0.01;
export const at = (x = 0, y = 0, z = 0, rx = 0, ry = 0, rz = 0, sx = 1, sy = sx, sz = sx) => new T.Matrix4().compose(new V(x, y, z), new T.Quaternion().setFromEuler(new T.Euler(rx, ry, rz, 'YXZ')), new V(sx, sy, sz));

/** 모서리를 깎은 상자. 깎인 면이 빛을 따로 받아 손으로 칠한 모서리가 된다. */
export function block(w, h, d, c = 0.06) {
  c = Math.min(c, w / 2.01, h / 2.01, d / 2.01); const [x, y, z] = [w / 2, h / 2, d / 2], p = [], n = [];
  if (c < 0.004) return new T.BoxGeometry(w, h, d).toNonIndexed();
  const quad = (a, b, e, f) => { const u = new V(...b).sub(new V(...a)), v = new V(...e).sub(new V(...a)), k = u.cross(v).normalize(), mid = new V(...a).add(new V(...e)); const q = k.dot(mid) < 0 ? [a, f, e, b] : [a, b, e, f]; if (k.dot(mid) < 0) k.negate(); for (const i of [0, 1, 2, 0, 2, 3]) { p.push(...q[i]); n.push(k.x, k.y, k.z); } };
  const tri = (a, b, e) => { const k = new V(...b).sub(new V(...a)).cross(new V(...e).sub(new V(...a))).normalize(); const q = k.dot(new V(...a)) < 0 ? [a, e, b] : [a, b, e]; if (k.dot(new V(...a)) < 0) k.negate(); for (const i of q) { p.push(...i); n.push(k.x, k.y, k.z); } };
  for (const s of [-1, 1]) {
    quad([s * x, -y + c, -z + c], [s * x, y - c, -z + c], [s * x, y - c, z - c], [s * x, -y + c, z - c]);
    quad([-x + c, s * y, -z + c], [x - c, s * y, -z + c], [x - c, s * y, z - c], [-x + c, s * y, z - c]);
    quad([-x + c, -y + c, s * z], [x - c, -y + c, s * z], [x - c, y - c, s * z], [-x + c, y - c, s * z]);
    for (const t of [-1, 1]) {
      quad([s * x, t * (y - c), -z + c], [s * (x - c), t * y, -z + c], [s * (x - c), t * y, z - c], [s * x, t * (y - c), z - c]);
      quad([s * x, -y + c, t * (z - c)], [s * (x - c), -y + c, t * z], [s * (x - c), y - c, t * z], [s * x, y - c, t * (z - c)]);
      quad([-x + c, s * y, t * (z - c)], [-x + c, s * (y - c), t * z], [x - c, s * (y - c), t * z], [x - c, s * y, t * (z - c)]);
      for (const r of [-1, 1]) tri([s * x, t * (y - c), r * (z - c)], [s * (x - c), t * y, r * (z - c)], [s * (x - c), t * (y - c), r * z]);
    }
  }
  const g = new T.BufferGeometry(); g.setAttribute('position', new T.Float32BufferAttribute(p, 3)); g.setAttribute('normal', new T.Float32BufferAttribute(n, 3)); g.setAttribute('uv', new T.Float32BufferAttribute(new Float32Array(p.length / 3 * 2), 2)); return g;
}
/** 옆모습(점들)을 두께만큼 밀어 낸 판. 점은 [z, y]이고 두께는 x쪽. */
export function slab(points, thick, bevel = 0.06) {
  const s = new T.Shape(points.map(([z, y]) => new T.Vector2(z, y)));
  const g = new T.ExtrudeGeometry(s, { depth: thick - 2 * bevel, bevelEnabled: bevel > 0, bevelThickness: bevel, bevelSize: bevel, bevelOffset: -bevel, bevelSegments: 1, curveSegments: 6 });
  g.translate(0, 0, -thick / 2 + bevel); g.rotateY(-Math.PI / 2); return g; // z→x
}
export const rod = (r0, r1, h, n = 20, open = false) => new T.CylinderGeometry(r1, r0, h, n, 1, open);
export const ball = (r, n = 18) => new T.SphereGeometry(r, n, Math.round(n * 0.7));
export const spin = (pts, n = 24) => new T.LatheGeometry(pts.map(([r, y]) => new T.Vector2(r, y)), n);
export const tube = (pts, r, n = 40, m = 7) => new T.TubeGeometry(new T.CatmullRomCurve3(pts.map((p) => new V(...p))), n, r, m);
export const flat = (w, h) => new T.PlaneGeometry(w, h);

export class Kit {
  constructor(maps = {}) { this.maps = maps; this.lots = new Map(); }
  /** color: 보이는 색, size: 선을 정하는 물건의 크기, glow: 스스로 내는 빛, ao: 그늘, uv: 무늬 배율(축을 따라) */
  add(geo, m, { color = '#888', map = '', size = 1, glow = 0, ao = 1, id = nextId(), uv = 0.12, turn = false, soft = false } = {}) {
    let g = geo.index ? geo.toNonIndexed() : geo.clone(); const pos = g.attributes.position, nor = g.attributes.normal, n = pos.count;
    const uvs = new Float32Array(n * 2), own = uv === 'own' ? g.attributes.uv : null, ou = ids * 0.37 % 1, ov = ids * 0.71 % 1;
    for (let i = 0; i < n; i++) {
      if (own) { uvs[2 * i] = own.getX(i); uvs[2 * i + 1] = own.getY(i); continue; }
      const f = i - i % 3, X = Math.abs(nor.getX(f)), Y = Math.abs(nor.getY(f)), Z = Math.abs(nor.getZ(f)), x = pos.getX(i), y = pos.getY(i), z = pos.getZ(i);
      let [u, v] = Y >= X && Y >= Z ? [x, z] : X >= Z ? [z, y] : [x, y]; if (turn) [u, v] = [v, u];
      uvs[2 * i] = u * uv + (map === 'wood' ? ou : 0); uvs[2 * i + 1] = v * uv + (map === 'wood' ? ov : 0);
    }
    if (m) g.applyMatrix4(m);
    if (m && m.determinant() < 0) { const p = g.attributes.position.array, q = g.attributes.normal.array; for (let i = 0; i < p.length; i += 9) for (const a of [p, q]) for (let k = 0; k < 3; k++) { const t = a[i + 3 + k]; a[i + 3 + k] = a[i + 6 + k]; a[i + 6 + k] = t; } }
    if (!this.lots.has(map)) this.lots.set(map, []);
    const c = typeof color === 'string' ? hex(color) : color;
    this.lots.get(map).push({ g, uvs, c, ink: [id, size, glow, ao], n }); return this;
  }
  /** 굽는다. 그늘을 드리우는 것은 겹(layer) 1에도 넣는다. */
  bake(group = new T.Group(), { casts = true, material = null } = {}) {
    for (const [map, lots] of this.lots) {
      const n = lots.reduce((a, l) => a + l.n, 0), P = new Float32Array(n * 3), N = new Float32Array(n * 3), U = new Float32Array(n * 2), C = new Uint8Array(n * 4), K = new Float32Array(n * 4); let o = 0;
      for (const l of lots) { P.set(l.g.attributes.position.array.subarray(0, l.n * 3), o * 3); N.set(l.g.attributes.normal.array.subarray(0, l.n * 3), o * 3); U.set(l.uvs, o * 2); const fn = typeof l.c === 'function', q = l.g.attributes.position.array; let col = l.c; for (let i = 0; i < l.n; i++) { const k = (o + i) * 4; if (fn && i % 3 === 0) { const j = i * 3; col = l.c((q[j] + q[j + 3] + q[j + 6]) / 3, (q[j + 1] + q[j + 4] + q[j + 7]) / 3, (q[j + 2] + q[j + 5] + q[j + 8]) / 3); } C[k] = col[0]; C[k + 1] = col[1]; C[k + 2] = col[2]; C[k + 3] = 255; K.set(l.ink, k); } o += l.n; l.g.dispose(); }
      const g = new T.BufferGeometry(); g.setAttribute('position', new T.BufferAttribute(P, 3)); g.setAttribute('normal', new T.BufferAttribute(N, 3)); g.setAttribute('uv', new T.BufferAttribute(U, 2)); g.setAttribute('aColor', new T.BufferAttribute(C, 4, true)); g.setAttribute('aInk', new T.BufferAttribute(K, 4));
      const mesh = new T.Mesh(g, material ?? stuff(this.maps, map)); if (casts) mesh.layers.enable(1); group.add(mesh);
    }
    this.lots.clear(); return group;
  }
  /** 겹쳐 찍을(instanced) 모양 하나로 굽는다. */
  shape() { const g = this.bake(new T.Group()).children[0]; return g.geometry; }
}
export function hex(s) { const v = parseInt(s.length === 4 ? s.slice(1).replace(/./g, '$&$&') : s.slice(1), 16); return [v >> 16, (v >> 8) & 255, v & 255]; }
const made = new Map();
function stuff(maps, key) { if (!made.has(key)) made.set(key, cel({ map: maps[key] ?? null })); return made.get(key); }

/** 같은 모양을 많이 찍는다. 바뀐 것만 다시 올린다. */
export class Stamp {
  constructor(scene, geometry, max, { casts = true, material = stuff({}, '') } = {}) {
    this.mesh = new T.InstancedMesh(geometry.clone(), material, max); this.n = 0; this.max = max; this.mesh.count = 0; this.mesh.frustumCulled = false; if (casts) this.mesh.layers.enable(1);
    this.tint = new T.InstancedBufferAttribute(new Float32Array(max * 4), 4); this.id = new T.InstancedBufferAttribute(new Float32Array(max), 1);
    this.mesh.geometry.setAttribute('iTint', this.tint); this.mesh.geometry.setAttribute('iId', this.id);
    this.mesh.instanceMatrix.setUsage(T.DynamicDrawUsage); this.tint.setUsage(T.DynamicDrawUsage); scene.add(this.mesh);
  }
  add(m, color = '#ffffff', glow = 0) { const i = this.n++; if (i >= this.max) throw new Error('out of room'); this.mesh.count = this.n; this.mesh.setMatrixAt(i, m); this.paint(i, color, glow); this.id.array[i] = nextId(); this.id.needsUpdate = true; return i; }
  put(i, m) { m.toArray(this.mesh.instanceMatrix.array, i * 16); this.mesh.instanceMatrix.needsUpdate = true; }
  paint(i, color, glow = 0) { const c = typeof color === 'string' ? hexed(color) : color; this.tone(i, c[0], c[1], c[2], glow); }
  tone(i, r, g, b, glow) { const a = this.tint.array, k = i * 4; if (Math.abs(a[k] - r) + Math.abs(a[k + 1] - g) + Math.abs(a[k + 2] - b) + Math.abs(a[k + 3] - glow) < 0.004) return; a[k] = r; a[k + 1] = g; a[k + 2] = b; a[k + 3] = glow; this.tint.needsUpdate = true; }
}
const seen = new Map();
export function hexed(s) { let v = seen.get(s); if (!v) seen.set(s, v = hex(s).map((x) => x / 255)); return v; }
