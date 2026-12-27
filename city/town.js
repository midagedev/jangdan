// 발아래의 도시: 땅과 길, 동네 건물, 강, 하늘, 낮은 구름, 비. 마천루 다섯은 towers.js.
import * as T from './lib/three.module.js';
import { U, AIR, G, TURN, PX, PZ } from './look.js';
import { dice } from './hand.js';
import { district, GLOW, FAR } from './life.js';
const cs = Math.cos(TURN), sn = Math.sin(TURN);
export const wide = (i, big = 3) => (((i % big) + big) % big === 0 ? 3.7 : 1.9);
const river = (x) => -800 - 26 * Math.sin(x * 0.0052 + 0.7), RW = 34;   // 가까운 동네(악기)와 먼 도시(구간)의 경계
const SHARED = /* glsl */`
float river(float x){ return -800.0 - 26.0 * sin(x * 0.0052 + 0.7); }
float hw(float i){ return mod(i, 3.0) < 0.5 ? 3.7 : 1.9; }
`;
const VW = /* glsl */`out vec3 vW; void main(){ vec4 w = modelMatrix * vec4(position, 1.0); vW = w.xyz; gl_Position = projectionMatrix * viewMatrix * w; }`;
const OUT = `layout(location = 0) out vec4 o; layout(location = 1) out vec4 k;`;

function ground() {
  const m = new T.ShaderMaterial({ glslVersion: T.GLSL3, uniforms: U, vertexShader: VW, fragmentShader: /* glsl */`${AIR}${SHARED} in vec3 vW; ${OUT}
void main(){
  vec2 p = vW.xz, g = GRID * p; float b = texture(uBrush, p * 0.006).r, dist = length(vW - cameraPosition);
  vec2 cell = floor(g / vec2(${PX}.0, ${PZ}.0) + 0.5), off = g - cell * vec2(${PX}.0, ${PZ}.0);           // 가장 가까운 길에서 떨어진 거리
  float wx = hw(cell.x), wz = hw(cell.y); bool X = abs(off.x) < wx, Z = abs(off.y) < wz; float big = X ? step(3.0, wx) : step(3.0, wz);
  vec2 pw = power(p, 0.0); float back = smoothstep(330.0, 420.0, -p.y);
  vec3 lot = mix(uEarth, uFace[1], 0.35 + 0.3 * b), c = lot * 0.85;
  float rz = abs(p.y - river(p.x)); bool wet = rz < ${RW}.0;
  if(X || Z){
    vec3 amber = mix(uLight[0], uLight[1], 0.45);
    // 길은 불빛이 고인 자리다. 넓은 길이 더 밝다.
    float glow = (big > 0.5 ? 0.34 + 0.40 * uBass : 0.20) * (0.86 + 0.3 * b); glow *= 1.0 - (0.35 + 0.25 * back) * (1.0 - uHot); vec3 road = mix(uEarth * 0.8, amber * vec3(1.0, 0.82, 0.70), glow * pw.x); float verge = step((X ? wx : wz) - 0.8, abs(X ? off.x : off.y)); road = mix(road, amber, verge * pw.x * (big > 0.5 ? 0.62 : 0.26) * (1.0 - (0.35 + 0.3 * back) * (1.0 - uHot)) * (X && Z ? 0.0 : 1.0));
    float s = X ? g.y : g.x, a = X ? off.x : off.y, w = X ? wx : wz; if(X && Z) { s = 3.0; }
    float lamp = step(abs(abs(a) - w + 0.45), 0.34) * step(fract(s / 6.0), 0.14); road = mix(road, mix(uLight[1], vec3(1.0, 0.96, 0.84), 0.5), lamp * pw.x);
    float mid = step(abs(a), 0.12) * step(3.0, w) * step(fract(s / 6.0), 0.5) * step(dist, 420.0); road = mix(road, road * 1.35, mid);
    float dir = a > 0.0 ? 1.0 : -1.0, id = (X ? cell.x : cell.y + 57.0), lane = floor(abs(a) / 1.35), sp = 0.10 + 0.05 * h1(vec2(id, lane)), t = fract(s * dir / 46.0 - uTime * sp + h1(vec2(id, lane + dir * 3.0)));
    float car = step(abs(mod(abs(a), 1.35) - 0.68), 0.40) * step(abs(a), w - 0.7) * (step(t, 0.055) + step(abs(t - 0.31), 0.025) + step(abs(t - 0.62), 0.03) * step(3.0, w)) * (X && Z ? 0.0 : 1.0);
    road = mix(road, dir > 0.0 ? vec3(1.0, 0.95, 0.78) : vec3(0.98, 0.32, 0.22), clamp(car, 0.0, 1.0) * mix(0.55, 1.0, pw.x));
    road = mix(road, mix(uLight[1], vec3(1.0, 0.97, 0.86), 0.25), pw.y * 0.95);
    c = wet && big < 0.5 ? c : road; if(wet && big < 0.5) X = Z = false;
  }
  if(wet && !(X || Z)){
    c = mix(uSky[0], uSky[1], 0.35 + 0.35 * step(0.53, b)); float ref = step(0.62, texture(uBrush, vec2(p.x * 0.035, p.y * 0.0035)).g) * smoothstep(4.0, ${RW}.0, rz); c = mix(c, mix(uLight[0], uLight[1], h1(floor(p.xx / 9.0))), ref * 0.55 * pw.x);
    c = mix(c, mix(uWarm[1], uWarm[2], 0.6), uHot * (0.45 + 0.4 * step(0.5, b))); c = mix(c, uLight[4], pw.y * 0.4 * step(0.5, b));
  }
  if(rz > ${RW}.0 && rz < ${RW + 5}.0) c = mix(c, lot * 1.5, 0.7);
  if(!(X || Z) && !wet) c = mix(c, mix(uLight[0], uLight[1], 0.4), pw.x * 0.15 + pw.y * 0.35);
  { float s = uSnow * (1.0 - 0.75 * uHot); vec3 white = mix(uSky[2], vec3(0.86, 0.91, 0.95), 0.72); if(!wet) c = mix(c, white * (X || Z ? 0.62 : 0.80), s * (X || Z ? 0.34 : 0.85)); }
  c = mix(c, c * vec3(0.45, 0.50, 0.62), uNight * (1.0 - pw.x)); c *= 1.0 - uSolo.y * 0.62; o = vec4(air(c, vW), 1.0); k = vec4(0.5, 0.9, 0.002, 0.0);
}` });
  const q = new T.Mesh(new T.PlaneGeometry(5200, 5200), m); q.rotation.x = -Math.PI / 2; q.position.set(0, G, -1200); q.frustumCulled = false; return q;
}

function houses(spots, tall) {
  const r = dice(411), B = [], blocks = []; let own = [0, 0, 0, 0]; const put = (x, z, w, d, y0, h, seed, kind, turn = 0) => { let a = own[1]; if (own[0] >= 0) { const q = district(cs * x - sn * z, sn * x + cs * z, spots, tall); if (q.t + q.side * 8 === own[0]) a = q.a; } B.push([x, z, w, d, y0, h, seed, kind, turn, own[0], a, own[2], own[3]]); };
  for (let i = -84; i < 84; i++) for (let j = -132; j < 40; j++) {
    const x0 = i * PX + wide(i) + 0.6, x1 = (i + 1) * PX - wide(i + 1) - 0.6, z0 = j * PZ + wide(j) + 0.6, z1 = (j + 1) * PZ - wide(j + 1) - 0.6;
    const mx = (x0 + x1) / 2, mz = (z0 + z1) / 2, X = cs * mx - sn * mz, Z = sn * mx + cs * mz;
    if (Z > -60 || Z < -1500 || Math.abs(X) > 130 + (60 - Z) * 1.02) continue; if (Math.abs(Z - river(X)) < RW + 10) continue;
    const near = Math.min(...spots.map((s) => Math.hypot(s.x - X, s.z - Z) - s.r)); if (near < 9) continue;
    const far = -Z > FAR - 40, q0 = district(X, Z, spots, tall); own = [q0.t < 0 ? -1 : q0.t + q0.side * 8, q0.a, q0.d, r()]; if (q0.t >= 0 && !q0.side) blocks.push({ ...q0, x: X, z: Z }); const core = Math.exp(-(((X - 20) / 330) ** 2) - (((Z + 330) / 240) ** 2));
    if (r() < 0.045) { if (!far) for (let q = 0; q < 6; q++) { const a = x0 + r() * (x1 - x0), b = z0 + r() * (z1 - z0), s = 1.8 + r() * 2; put(a, b, s, s, 0, 1.4 + r() * 2.2, r(), 3, r() * 3); } continue; }   // 공원의 나무
    const nx = far ? 1 : 1 + (r() < 0.62), nz = far ? 1 : 1 + (r() < 0.5), w = (x1 - x0) / nx, d = (z1 - z0) / nz;
    for (let a = 0; a < nx; a++) for (let b = 0; b < nz; b++) {
      if (r() < 0.05) continue; const h = (5 + 9 * r() + 9 * core * (0.35 + 0.9 * r())) * (far ? 1.6 : 1), ww = w * (0.8 + 0.17 * r()), dd = d * (0.8 + 0.17 * r()), x = x0 + w * (a + 0.5), z = z0 + d * (b + 0.5), seed = r(), kind = r() < 0.34 ? 1 : r() < 0.5 ? 2 : 0;
      if (h > 15 && !far && r() < 0.6) { const c = 0.45 + r() * 0.2, k = 0.62 + r() * 0.16; put(x, z, ww, dd, 0, h * c, seed, kind); put(x, z, ww * k, dd * k, h * c, h * (1 - c), seed + 0.003, kind); if (r() < 0.5) put(x, z, ww * k * 0.5, dd * k * 0.5, h, 2.4, seed + 0.006, 4); if (r() < 0.2) put(x, z, 0.35, 0.35, h, 4 + r() * 4, seed + 0.009, 4); }
      else { put(x, z, ww, dd, 0, h, seed, kind); if (!far) { if (r() < 0.6) put(x + ww * (r() - 0.5) * 0.4, z + dd * (r() - 0.5) * 0.4, 1.6 + r() * 1.6, 1.4 + r() * 1.6, h, 0.9 + r() * 1.1, seed + 0.006, 4); if (r() < 0.0) put(x, z, 1, 1, h, 1, seed + 0.009, 4); } }
    }
  }
  const N = B.length, geo = new T.BoxGeometry(1, 1, 1); geo.translate(0, 0.5, 0); const im = new T.InstancedMesh(geo, null, N), A = new Float32Array(N * 4), D = new Float32Array(N * 4), O = new Float32Array(N * 4), m4 = new T.Matrix4(), q4 = new T.Quaternion(), up = new T.Vector3(0, 1, 0), P = new T.Vector3(), S = new T.Vector3();
  B.forEach(([x, z, w, d, y0, h, seed, kind, turn, ...o], i) => { O.set(o, i * 4); const X = cs * x - sn * z, Z = sn * x + cs * z; q4.setFromAxisAngle(up, -TURN + turn); m4.compose(P.set(X, G + y0, Z), q4, S.set(w, h, d)); im.setMatrixAt(i, m4); A.set([seed % 1, kind, X, Z], i * 4); D.set([w, h, d, y0], i * 4); });
  geo.setAttribute('aA', new T.InstancedBufferAttribute(A, 4)); geo.setAttribute('aB', new T.InstancedBufferAttribute(O, 4)); geo.setAttribute('aD', new T.InstancedBufferAttribute(D, 4)); im.frustumCulled = false;
  im.material = new T.ShaderMaterial({ glslVersion: T.GLSL3, uniforms: U, vertexShader: /* glsl */`${AIR}${GLOW} uniform vec4 uLay; in vec4 aA, aD, aB; flat out vec4 vG; flat out float vT; out vec3 vW, vN, vL; flat out vec4 vA, vD; flat out vec2 vP;
// 동네의 짜임: 물결치는 능선, 뭉친 언덕, 뒤로 갈수록 높은 계단, 고른 들
float lay(vec2 p){ float a = uLay.y, f = 0.016 * uLay.z; vec2 d = vec2(cos(a), sin(a)); float u = dot(p, d), v = dot(p, vec2(-d.y, d.x)); int m = int(uLay.x + 0.5); if(m == 1) return 0.55 + 1.35 * smoothstep(-0.2, 0.9, sin(u * f + uLay.w)); if(m == 2) return 0.55 + 1.7 * smoothstep(0.1, 0.8, sin(u * f * 1.3 + uLay.w) * sin(v * f * 1.3 + uLay.w * 1.7)); if(m == 3) return 0.60 + 1.2 * smoothstep(300.0, 720.0, -p.y); return 1.0; }
void main(){ vL = position * aD.xyz; vN = normal; vA = aA; vD = aD; vP = power(aA.zw, fract(aA.x * 7.0)); vG = glow(aB, aA.x); vT = aB.x; vG.x *= mix(1.0, lay(aA.zw), aB.x < -0.5 ? 0.0 : aB.x > 7.5 ? 1.0 : 0.30); vec4 w = instanceMatrix * vec4(position, 1.0); w.y += vP.y * 2.6 * step(position.y, 2.0) * position.y; float rise = clamp(uRise * 1.6 - 0.6 * fract(aA.x * 3.7), 0.0, 1.0); w.y = GY + (w.y - GY) * (aA.y > 2.5 && aA.y < 3.5 ? 1.0 : min(mix(1.0, uTall, 0.6) * max(vG.x, 0.05), 58.0 / max(aD.y + aD.w, 1.0))) * rise - (1.0 - rise) * 3.0; vW = w.xyz; gl_Position = projectionMatrix * viewMatrix * w; }`,
    fragmentShader: /* glsl */`${AIR} in vec3 vW, vN, vL; flat in vec4 vA, vD, vG; flat in vec2 vP; flat in float vT; ${OUT}
void main(){
  float s = vA.x, kind = vA.y, b = texture(uBrush, vW.xz * 0.011 + vW.y * 0.01).r, dist = length(vW - cameraPosition); vec3 c;
  bool away = vT < -0.5; bool front = !away && vT < 7.5; float e = vG.y, roof = vG.z; vec3 C = away ? mix(uLight[1], uLight[0], 0.3) : uLight[int(mod(vT, 8.0))], hotC = mix(C, vec3(1.0, 0.96, 0.82), 0.38), tint = mix(uLight[int(floor(fract(s * 13.7) * 5.0))], C, away ? 0.4 : 0.72), wallA = mix(uFace[0], uFace[2], 0.30 * s) * (0.70 + 0.34 * fract(s * 5.3)), wallB = uFace[1] * (0.74 + 0.3 * fract(s * 5.3));
  float ty = vL.y + vD.w, on = vP.x, hot = uHot; 
  if(kind > 2.5 && kind < 3.5){ c = mix(uFace[1], uFace[2], step(0.5, vN.y)) * vec3(0.72, 0.95, 0.72); }
  else if(vN.y > 0.5){ c = mix(wallA, uFace[2], 0.45) * (1.02 + 0.22 * (b - 0.5)); vec2 q = abs(vL.xz) - vD.xz * 0.5; c *= 1.0 - 0.36 * step(-0.6, max(q.x, q.y)) * step(kind, 2.5); c = mix(c, mix(uWarm[1], uWarm[2], 0.25 + 0.5 * fract(s * 7.7)), hot * 0.88); c = mix(c, mix(uSky[2], vec3(0.88, 0.93, 0.97), 0.75) * (0.86 + 0.12 * step(0.5, b)), uSnow * (1.0 - 0.7 * hot) * 0.92); if(front && hot < 0.5) c = mix(c, C * 0.55, 0.20 * (1.0 - 0.6 * uSnow)); c = mix(c, hotC, min(1.0, (0.35 + 0.65 * roof) * e * 1.05)); c = mix(c, uLight[int(uFire.z)], uFire.w * 0.55 * step(length(vA.zw - uFire.xy), 330.0)); }
  else {
    bool side = abs(vN.x) > 0.5; float u = side ? vL.z + vD.z * 0.5 : vL.x + vD.x * 0.5, W = side ? vD.z : vD.x; c = side ? wallB : wallA; if(vN.z < -0.5) c = wallB;
    c = mix(c, uWarm[1] * (side ? 0.55 : 0.8), hot * 0.0); c = mix(c, mix(uWarm[0], uSky[0], 0.18) * (side ? 0.58 : 0.80), hot * 0.92);
    // 길의 불빛이 밑동에 닿는다
    float g = 1.0 - ty / 15.0 + (b - 0.5) * 0.5; c = mix(c, mix(uLight[0], uLight[1], 0.3), on * (0.16 * step(0.0, g) + 0.18 * step(0.55, g)));
    if(kind < 2.5){
      float wd = kind > 1.5 ? 3.6 : kind > 0.5 ? 1.5 : 2.2, fl = kind > 0.5 && kind < 1.5 ? 2.9 : 2.3, n = max(2.0, floor(W / wd)); vec2 q = vec2(u / W * n, ty / fl), id = floor(q), f = fract(q); vec2 aa = fwidth(q) * 0.7;
      float x0 = kind > 1.5 ? 0.08 : 0.24, win = smoothstep(x0 - aa.x, x0 + aa.x, f.x) * smoothstep(1.0 - x0 + aa.x, 1.0 - x0 - aa.x, f.x) * smoothstep(0.30 - aa.y, 0.30 + aa.y, f.y) * smoothstep(0.82 + aa.y, 0.82 - aa.y, f.y) * step(vL.y, vD.y - 0.9);
      float r = h1(id + vec2(floor(s * 991.0), side ? 31.0 : 7.0)), lit = step(r, max(mix(0.03, away ? (0.08 + 0.72 * e) * (1.0 - 0.8 * uOut * (1.0 - hot)) : ((front ? 0.10 : 0.055) + 0.36 * hot) * (1.0 - 0.9 * uOut * (1.0 - hot)), on), away ? 0.0 : 0.80 * e) + vP.y * 0.6);
      // 가락: 한 음마다 몇 창이 튄다
      vec3 l = mix(tint, uLight[1], 0.35) * (0.72 + 0.34 * fract(r * 37.0)); l = mix(l, vec3(1.0, 0.95, 0.8), vP.y * 0.8); l = away ? l * (0.55 + 0.6 * e) : mix(l, hotC, min(1.0, e * 1.3));
      c = mix(c, mix(c * 0.58, l, lit), win);
    }
  }
  if(front && vN.y < 0.5 && kind < 2.5) c = mix(c, C * 0.34, 0.16 * (1.0 - uHot)); if(!away && vN.y < 0.5) c = mix(c, C * 0.92, e * (0.34 + 0.22 * roof)); c = mix(c, c * vec3(0.42, 0.46, 0.58), uNight * (1.0 - on) * (1.0 - min(1.0, e * 1.5))); c *= vG.w; c = mix(c, mix(uLight[0], uLight[1], 0.35), vP.y * 0.60);
  o = vec4(air(c, away ? mix(cameraPosition, vW, vec3(0.55, 1.0, 0.55)) : mix(vW, mix(cameraPosition, vW, vec3(0.55, 1.0, 0.55)), min(1.0, e * 1.6))), 1.0); k = vec4(vN.xy * 0.5 + 0.5, fract(s * 0.97 + vN.x * 0.013 + 0.01), clamp(78.0 / dist, 0.05, 0.30) * step(dist, 900.0));
}` });
  return { mesh: im, N, blocks };
}

function sky() {
  const m = new T.ShaderMaterial({ glslVersion: T.GLSL3, side: T.BackSide, depthWrite: false, uniforms: { ...U, uOpen: { value: 0 } }, vertexShader: `out vec3 vD; void main(){ vD = position; gl_Position = projectionMatrix * viewMatrix * vec4(position + cameraPosition, 1.0); }`,
    fragmentShader: /* glsl */`${AIR} uniform float uOpen, uStar, uMilky, uAurora, uMeteor; uniform vec3 uSun; in vec3 vD; ${OUT}
// 별: 칸마다 하나, 끝이 선 점
float stars(vec2 q, float many){ vec2 c = floor(q), f = fract(q) - 0.5; float r = h1(c), z = h1(c + 7.3); vec2 o = (vec2(h1(c + 1.7), h1(c + 4.1)) - 0.5) * 0.7; return step(r, many) * step(length(f - o), mix(0.05, 0.085, z * z * z)) * (0.55 + 0.45 * z); }
void main(){
  vec3 d = normalize(vD); float az = atan(d.x, -d.z), el = d.y; vec2 q = vec2(az * 0.42, el * 1.25); float b = texture(uBrush, q * 0.9).r, b2 = texture(uBrush, q * 2.3 + 0.37).r;
  float e = el + (b - 0.5) * 0.05; vec3 cool = mix(fogTone(), uSky[1], smoothstep(0.02, 0.10, e)); cool = mix(cool, uSky[0], step(0.17, e)); cool = mix(cool, uSky[0] * 0.8, step(0.33, e));
  vec3 warm = e < 0.05 ? uWarm[2] : e < 0.13 ? mix(uWarm[2], uWarm[1], 0.55) : e < 0.23 ? uWarm[1] : e < 0.36 ? mix(uWarm[1], uWarm[0], 0.55) : uWarm[0];
  warm = mix(warm, mix(uSky[2], vec3(0.62, 0.84, 0.82), 0.45), step(0.40, e) * 0.45 + step(0.52, e) * 0.35); vec2 s = vec2(az - uSun.x, el - uSun.y); float sun = length(s) / uSun.z;
  // 해: 살 없이 둥근 한 장. 위로 갈수록 갠 하늘빛
  if(sun < 0.165) warm = mix(warm, uWarm[2], 0.75); if(sun < 0.118) warm = mix(uLight[4], vec3(1.0), 0.25); 
  float gate = uOpen * 1.9, edge = sun + (b2 - 0.5) * 0.35 + (b - 0.5) * 0.3; float open = step(edge, gate) * step(0.01, uOpen);
  // 갠 밤: 별, 은하수, 오로라. 구름이 그 위를 덮는다
  float clr = max(uStar, uMilky); if(clr > 0.01){ vec2 sp = vec2(az, el) * 34.0; float band = 0.0;
    if(uMilky > 0.01){ vec2 r = vec2(az, el - 0.112 - az * 0.075); float n = texture(uBrush, r * vec2(0.8, 1.7) + 0.13).r, n2 = texture(uBrush, r * vec2(2.2, 4.0) + 0.5).r, w = abs(r.y) + (n - 0.5) * 0.085 + (n2 - 0.5) * 0.035; vec3 milk = mix(uSky[2], vec3(0.80, 0.88, 0.98), 0.45); cool = mix(cool, cool * 0.55, uMilky); band = step(w, 0.058); cool = mix(cool, mix(cool, milk, 0.30), band * uMilky); cool = mix(cool, mix(cool, milk, 0.42), step(w, 0.030) * uMilky); cool = mix(cool, uSky[0] * 0.62, step(abs(r.y + 0.004 + (n - 0.5) * 0.06), 0.0015 + 0.011 * n2) * 0.55 * uMilky); }
    if(uAurora > 0.01) for(int i = 0; i < 3; i++){ float fi = float(i), base = 0.052 + 0.042 * fi + 0.016 * sin(az * (4.0 + fi) + uTime * 0.05 + fi * 2.1) + 0.007 * sin(az * 11.0 - uTime * 0.08 + fi), h = 0.052 + 0.016 * sin(az * 3.0 + fi * 1.7), u = (el - base) / h, folds = step(0.45, texture(uBrush, vec2(az * 1.6 + fi * 0.3, 0.2 + uTime * 0.002)).r); if(u > 0.0 && u < 1.0) cool = mix(cool, uLight[i == 1 ? 0 : 3], uAurora * (u < 0.28 ? 0.42 : u < 0.62 ? 0.25 : 0.12) * (0.65 + 0.35 * folds)); }
    float st = max(stars(sp, 0.20), max(stars(sp * 2.1 + 11.0, 0.16 + 0.55 * band * uMilky), uMilky * stars(sp * 3.3 + 5.0, 0.12 + 0.6 * band))); cool = mix(cool, vec3(0.97, 0.96, 0.88), st * clr * smoothstep(0.025, 0.05, el));
    float mt = (uTime - uMeteor) / 0.7; if(mt > 0.0 && mt < 1.0){ vec2 a = vec2(-0.20, 0.165), d = normalize(vec2(0.97, -0.20)), v = vec2(az, el) - a; float u = dot(v, d), head = mt * 0.52, tail = head - 0.16 * sin(mt * 3.14); cool = mix(cool, vec3(1.0, 0.98, 0.88), step(tail, u) * step(u, head) * step(abs(dot(v, vec2(-d.y, d.x))), 0.0032 * (u - tail) / max(0.001, head - tail))); } }
  // 비구름 두 겹
  float c1 = step(0.52, b + 0.25 * b2 - 0.10 - 0.3 * smoothstep(0.12, 0.0, el)), c2 = step(0.60, texture(uBrush, q * vec2(0.55, 1.5) + vec2(uTime * 0.002, 0.6)).r + 0.1 * b2);
  float lid = 1.0 - clr; c1 *= max(lid, step(0.62, b2) * 0.8 * (1.0 - uMilky)); c2 *= max(lid, step(0.66, b2) * 0.8 * (1.0 - uMilky)); cool = mix(cool, mix(uSky[1], uSky[2], 0.32), c1 * 0.8 * step(0.03, el)); cool = mix(cool, mix(uSky[0], uSky[1], 0.4), c2 * step(0.05, el)); cool = dusk(cool); vec3 c = mix(cool, warm, open);
  float rim = step(gate, edge) * step(edge, gate + 0.07) * step(0.01, uOpen); c = mix(c, mix(uWarm[2], uLight[4], 0.4), rim); 
  vec3 bits = mix(uWarm[2], uLight[4], 0.45); if(open > 0.5){ float n1 = texture(uBrush, q * vec2(0.55, 2.3) + vec2(0.21 + uTime * 0.0015, 0.1)).r, n2 = texture(uBrush, q * vec2(1.4, 4.6) + 0.4).r, m = n1 + 0.22 * n2 - 0.30 * smoothstep(0.16, 0.02, el); c = mix(c, mix(uWarm[1], uWarm[0], 0.35), step(0.63, m) * 0.85); c = mix(c, bits, step(0.63, m) * step(m, 0.69) * 0.9); }
  // 먼 산 두 겹
  float h1a = 0.030 + 0.030 * texture(uBrush, vec2(az * 0.55, 0.3)).r + 0.008 * texture(uBrush, vec2(az * 2.6, 0.7)).g; if(el < h1a) c = mix(fogTone(), mix(uSky[0], uWarm[0], uHot), 0.42);
  float h2 = 0.012 + 0.022 * texture(uBrush, vec2(az * 0.9 + 0.4, 0.8)).r; if(el < h2) c = mix(fogTone(), mix(uSky[0], uWarm[0], uHot), 0.18); if(el < -0.02) c = fogTone();
  o = vec4(c, 1.0); k = vec4(0.5, 0.5, 0.001, 0.0);
}` });
  const q = new T.Mesh(new T.SphereGeometry(2300, 40, 24), m); q.frustumCulled = false; q.renderOrder = -2; return q;
}

// 낮게 깔린 구름 조각: 마천루의 허리에 걸려 높이를 알린다.
function clouds() {
  const g = new T.Group(), m = new T.ShaderMaterial({ glslVersion: T.GLSL3, uniforms: { ...U, uAway: { value: 0 } }, transparent: true, depthWrite: false, vertexShader: `out vec2 q; out vec3 vW; void main(){ q = uv; vec4 w = modelMatrix * vec4(position, 1.0); vW = w.xyz; gl_Position = projectionMatrix * viewMatrix * w; }`,
    fragmentShader: /* glsl */`${AIR} uniform float uAway; in vec2 q; in vec3 vW; ${OUT} void main(){ vec2 p = q * 2.0 - 1.0; float s = fract(vW.y * 0.071), b = texture(uBrush, vec2(q.x * 0.9, q.y * 0.32) + s).r, b2 = texture(uBrush, q * vec2(2.6, 1.0) + s).r; float a = length(p * vec2(1.0, 1.25)) + (b - 0.5) * 1.1 + (b2 - 0.5) * 0.4; if(a > 0.62 - uAway) discard;
    vec3 c = mix(fogTone(), uSky[2], 0.4); c = mix(c * 0.86, c * 1.12, step(0.0, p.y + (b2 - 0.5) * 0.9)); c = mix(c, mix(uWarm[2], uLight[4], 0.35), uHot * 0.7); o = vec4(c, 0.62); k = vec4(0.5, 0.5, 0.003, 0.0); }` });
  for (const [x, y, z, w, h] of [[-128, -118, -196, 120, 26], [70, -132, -232, 150, 26], [-30, -140, -250, 110, 20], [190, -96, -300, 170, 34], [-250, -88, -380, 220, 40], [20, -84, -470, 260, 34], [330, -70, -560, 280, 44], [-120, -60, -760, 380, 46]]) { const c = new T.Mesh(new T.PlaneGeometry(w, h), m); c.position.set(x, y, z); c.rotation.x = -0.42; c.renderOrder = 5; c.userData = { x, v: 1.2 + (w % 7) * 0.3 }; g.add(c); }
  return { g, m };
}

function rain() {
  const N = 1100, r = dice(77), P = new Float32Array(N * 4), g = new T.InstancedBufferGeometry(); g.setAttribute('position', new T.BufferAttribute(new Float32Array([-1, 0, 0, 1, 0, 0, 1, 1, 0, -1, 1, 0]), 3)); g.setIndex([0, 1, 2, 0, 2, 3]);
  for (let i = 0; i < N; i++) P.set([r(), r(), r(), r()], i * 4); g.setAttribute('aP', new T.InstancedBufferAttribute(P, 4)); g.instanceCount = N;
  const m = new T.ShaderMaterial({ glslVersion: T.GLSL3, transparent: true, depthWrite: false, side: T.DoubleSide, uniforms: { ...U, uRain: { value: 1 }, uFall: { value: 0 } }, vertexShader: /* glsl */`in vec4 aP; uniform float uFall, uRain, uSnow, uTime; out float a; out vec2 qs; void main(){ vec3 s = vec3(130.0, 210.0, 130.0); float y = 1.0 - fract(aP.y + uFall * (0.8 + 0.4 * aP.w)); vec3 p = vec3((aP.x - 0.5) * s.x, (y - 0.86) * s.y, -5.0 - aP.z * s.z); p.xz += cameraPosition.xz; p.y += cameraPosition.y + position.y * (5.0 + 5.0 * aP.w) * (1.0 - uSnow); p.x += position.y * 0.5 * (1.0 - uSnow) + uSnow * sin(uTime * (0.5 + aP.x) + aP.z * 40.0) * 2.5; qs = vec2(position.x, position.y * 2.0 - 1.0) * uSnow; vec4 v = viewMatrix * vec4(p, 1.0); float fl = (0.16 + 0.20 * aP.w) * (1.0 + -v.z * 0.012); v.x += position.x * mix(0.022 * (1.0 + -v.z * 0.022), fl, uSnow); v.y += (position.y * 2.0 - 1.0) * fl * uSnow; a = mix(0.12 + 0.24 * aP.w, 0.62 + 0.3 * aP.w, uSnow) * step(aP.w, uRain * 1.01); gl_Position = projectionMatrix * v; }`,
    fragmentShader: `precision highp float; uniform vec3 uLight[5]; in float a; in vec2 qs; ${OUT} void main(){ if(a < 0.01 || length(qs) > 0.9) discard; o = vec4(mix(vec3(0.80, 0.93, 0.95), uLight[4], 0.2), a); k = vec4(0.5, 0.5, 0.001, 0.0); }` });
  const q = new T.Mesh(g, m); q.frustumCulled = false; q.renderOrder = 9; return q;
}

export function town(scene, spots, tall) {
  const s = sky(), gr = ground(), h = houses(spots, tall), c = clouds(), r = rain(); scene.add(s, gr, h.mesh, c.g, r);
  return { count: h.N, blocks: h.blocks, sky: s, clouds: c.g, rain: r, update(dt, t, { open, wet, solo = 0 }) { s.material.uniforms.uOpen.value = open; c.m.uniforms.uAway.value = open * 0.35 + solo * 0.5; r.material.uniforms.uRain.value = wet; r.material.uniforms.uFall.value += dt * (1.05 - 0.97 * U.uSnow.value); for (const q of c.g.children) q.position.x = q.userData.x + Math.sin(t * 0.03 * q.userData.v) * 14; } };
}
