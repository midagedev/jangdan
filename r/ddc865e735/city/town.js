// 발아래의 도시: 땅과 길, 동네 건물, 강, 하늘, 낮은 구름, 비. 마천루 다섯은 towers.js.
import * as T from './lib/three.module.js';
import { U, AIR, G, TURN, PX, PZ } from './look.js';
import { dice } from './hand.js';
import { district, GLOW, FAR } from './life.js';
import { forms } from './forms.js';
import { plan, waters, SX, SZ } from './blocks.js';
import { roofs } from './drone.js';
import { lots, RING } from './lots.js';
const cs = Math.cos(TURN), sn = Math.sin(TURN);
const SHARED = /* glsl */`
uniform vec4 uRiver, uCanal, uDia, uLot[5], uMall; uniform float uTilt; uniform sampler2D uLand;
float hw(float i){ return mod(i, 9.0) < 0.5 ? 6.4 : mod(i, 3.0) < 0.5 ? 3.7 : 1.7; }
// x = 강까지(음수면 물), y = 물길까지, z = 빗긴 큰길까지, w = 강의 어느 쪽(음수면 건너)
vec4 shore(vec2 p){ float zr = uRiver.x + uRiver.y * sin(p.x * 0.0068 + uRiver.z) + p.x * uTilt; float a = abs(p.y - zr) - uRiver.w, b = uCanal.w > 0.0 && p.y > zr ? abs(p.x - uCanal.x + p.y * ${Math.tan(TURN).toFixed(5)} - uCanal.y * sin(p.y * 0.021 + uCanal.z)) - uCanal.w : 1000.0, d = uDia.w > 0.0 && p.y < zr ? abs((p.x - uDia.x) * cos(uDia.z) + (p.y - uDia.y) * sin(uDia.z)) - uDia.w : 1000.0; return vec4(a, b, d, p.y - zr); }
`;
const VW = /* glsl */`out vec3 vW; void main(){ vec4 w = modelMatrix * vec4(position, 1.0); vW = w.xyz; gl_Position = projectionMatrix * viewMatrix * w; }`;
const OUT = `layout(location = 0) out vec4 o; layout(location = 1) out vec4 k;`;

function ground() {
  const m = new T.ShaderMaterial({ glslVersion: T.GLSL3, uniforms: { ...U, ...W }, vertexShader: VW, fragmentShader: /* glsl */`${AIR}${SHARED} uniform highp sampler2D uLife; uniform float uBreath; in vec3 vW; ${OUT}
void main(){
  vec2 p = vW.xz, g = GRID * p; float b = texture(uBrush, p * 0.006).r, dist = length(vW - cameraPosition);
  vec2 cell = floor(g / vec2(${PX}.0, ${PZ}.0) + 0.5), off = g - cell * vec2(${PX}.0, ${PZ}.0);           // 가장 가까운 길에서 떨어진 거리
  float wx = hw(cell.x), wz = hw(cell.y); vec2 sb = floor(g / vec2(54.0, 45.0)); vec4 ld = texelFetch(uLand, ivec2(int(mod(sb.x + 32.0, 64.0)), int(mod(sb.y + 48.0, 64.0))), 0); float use = floor(ld.r * 255.0 / 40.0 + 0.5); bool X = abs(off.x) < wx, Z = abs(off.y) < wz; if(use > 0.5){ X = X && wx > 3.0; Z = Z && wz > 3.0; } float plaza = -1.0; vec2 pq = vec2(0.0);
  for(int i = 0; i < 5; i++){ vec4 L = uLot[i]; vec2 q = abs(g - L.xy) - L.zw, e = vec2(max(${RING}, wx), max(${RING}, wz)); if(q.x > ${RING} || q.y > ${RING}) continue; if(q.x < -e.x && q.y < -e.y){ X = Z = false; plaza = min(-e.x - q.x, -e.y - q.y); pq = g - L.xy; } else { X = abs(q.x) < e.x && q.y < ${RING}; Z = abs(q.y) < e.y && q.x < ${RING}; wx = e.x; wz = e.y; } use = 0.0; }
  bool way = false; { vec2 q = g - uMall.xy; if(plaza < 0.0 && abs(q.x) < uMall.z - 1.7 && abs(q.y) < uMall.w && !(Z && wz > 3.0)){ way = true; X = Z = false; pq = q; use = 0.0; } }
  vec4 sw = shore(p); bool dia = sw.z < 0.0 && !(X && wx > 3.0) && !(Z && wz > 3.0); if(dia){ X = true; Z = false; off.x = sw.z + uDia.w; wx = uDia.w; g.y = p.y; cell.x = 77.0; } float big = X ? step(3.0, wx) : step(3.0, wz);
  vec2 pw = power(p, 0.0); float back = smoothstep(330.0, 420.0, -p.y);
  vec3 lot = mix(uEarth, uFace[1], 0.35 + 0.3 * b), c = lot * 0.85; vec2 sq = (fract(g / vec2(54.0, 45.0)) - 0.5) * vec2(54.0, 45.0);
  vec3 grass = mix(mix(uFace[1], vec3(0.20, 0.38, 0.26), 0.55), uFace[2], 0.10 + 0.22 * step(0.52, b)); grass = mix(grass, mix(uWarm[0], uWarm[1], 0.5), uHot * 0.55);
  if(use > 1.5 && use < 2.5){ c = grass; float path = abs(length(sq * vec2(0.85, 1.05)) - 11.0 - 3.0 * sin(atan(sq.x, sq.y) * 3.0 + ld.g * 40.0)); c = mix(c, mix(lot, uFace[2], 0.7), step(path, 0.9)); if(length((sq - vec2(4.0, 1.0)) * vec2(0.8, 1.2)) + (b - 0.5) * 4.0 < 6.0) c = mix(uSky[1], uSky[2], 0.5 + 0.5 * step(0.55, b)); }
  else if(use > 2.5 && use < 3.5){ vec2 q = abs(sq); float r = length(max(q - vec2(9.0, 0.0), 0.0) * vec2(1.0, 1.0)); r = max(r, q.y); c = mix(lot, uFace[2], 0.25); if(r < 14.5) c = mix(mix(uFace[1], uLight[2], 0.34), uWarm[1], uHot * 0.4); if(r < 14.5 && fract(r * 0.62) < 0.14) c = mix(c, uFace[2], 0.55); if(r < 9.6) c = grass * (1.0 + 0.10 * step(0.5, fract(sq.x / 6.0))); if(r < 9.0 && (abs(sq.x) < 0.3 || abs(r - 8.6) < 0.3 || abs(length(sq) - 3.4) < 0.3)) c = mix(c, vec3(0.9, 0.95, 0.9), 0.55); c = mix(c, mix(uLight[1], vec3(1.0, 0.97, 0.84), 0.5), 0.14); }
  else if(use > 3.5 && use < 4.5){ c = mix(lot, uFace[2], 0.42 + 0.10 * step(0.5, fract((sq.x + sq.y) / 7.0))); }
  else if(use > 4.5) c = mix(lot, grass, 0.55);
  // 탑의 광장: 보도 테두리와 네모 돌. 가로수 길: 잔디 사이 돌길
  if(plaza >= 0.0){ c = mix(lot, uFace[2], plaza < 2.6 ? 0.85 : 0.50); vec2 j = abs(fract(pq / 6.0) - 0.5); if(plaza > 2.6 && max(j.x, j.y) > 0.475) c *= 0.84; if(abs(plaza - 2.6) < 0.22) c *= 0.72; }
  if(way){ c = abs(pq.x) < 3.0 ? mix(lot, uFace[2], 0.80) * (fract(pq.y / 5.0) < 0.06 ? 0.86 : 1.0) : grass; }
  float rz = min(sw.x, sw.y); bool wet = rz < 0.0, main_ = sw.x < 0.0;
  if(X || Z){
    vec3 amber = mix(uLight[0], uLight[1], 0.45);
    // 길은 불빛이 고인 자리다. 넓은 길이 더 밝다.
    float glow = (big > 0.5 ? 0.34 + 0.40 * uBass : 0.20) * (0.86 + 0.3 * b); glow *= 1.0 - (0.35 + 0.25 * back) * (1.0 - uHot); vec3 road = mix(uEarth * 0.8, amber * vec3(1.0, 0.82, 0.70), glow * pw.x * ((X ? wx : wz) > 5.0 ? 1.35 : 1.0)); float verge = step((X ? wx : wz) - 0.8, abs(X ? off.x : off.y)); road = mix(road, amber, verge * pw.x * (big > 0.5 ? 0.62 : 0.26) * (1.0 - (0.35 + 0.3 * back) * (1.0 - uHot)) * (X && Z ? 0.0 : 1.0));
    float s = X ? g.y : g.x, a = X ? off.x : off.y, w = X ? wx : wz; if(X && Z) { s = 3.0; }
    float lamp = step(abs(abs(a) - w + 0.45), 0.34) * step(fract(s / 6.0), 0.14); road = mix(road, mix(uLight[1], vec3(1.0, 0.96, 0.84), 0.5), lamp * pw.x);
    float mid = step(abs(a), 0.12) * step(3.0, w) * step(fract(s / 6.0), 0.5) * step(dist, 420.0); road = mix(road, road * 1.35, mid);
    float dir = a > 0.0 ? 1.0 : -1.0, id = (X ? cell.x : cell.y + 57.0), lane = floor(abs(a) / 1.35), sp = 0.10 + 0.05 * h1(vec2(id, lane)), t = fract(s * dir / 46.0 - uTime * sp + h1(vec2(id, lane + dir * 3.0)));
    float car = step(abs(mod(abs(a), 1.35) - 0.68), 0.40) * step(abs(a), w - 0.7) * (step(t, 0.055) + step(abs(t - 0.31), 0.025) + step(abs(t - 0.62), 0.03) * step(3.0, w)) * (X && Z ? 0.0 : 1.0);
    road = mix(road, dir > 0.0 ? vec3(1.0, 0.95, 0.78) : vec3(0.98, 0.32, 0.22), clamp(car, 0.0, 1.0) * mix(0.55, 1.0, pw.x));
    road = mix(road, mix(uLight[1], vec3(1.0, 0.97, 0.86), 0.25), pw.y * 0.95);
    bool over = !wet || (main_ ? (X && wx > 5.0) || dia : big > 0.5); c = over ? road : c; if(!over) X = Z = false;
  }
  if(wet && !(X || Z)){
    c = mix(uSky[0], uSky[1], 0.35 + 0.35 * step(0.53, b)); float ref = step(0.62, texture(uBrush, vec2(p.x * 0.035, p.y * 0.0035)).g) * smoothstep(-uRiver.w, 0.0, rz); c = mix(c, mix(uLight[0], uLight[1], h1(floor(p.xx / 9.0))), ref * 0.55 * pw.x);
    c = mix(c, mix(uWarm[1], uWarm[2], 0.6), uHot * (0.45 + 0.4 * step(0.5, b))); c = mix(c, uLight[4], pw.y * 0.4 * step(0.5, b));
  }
  if(rz > 0.0 && rz < 2.4 && !(X || Z)) c = mix(c, mix(lot, uFace[2], 0.6), 0.9);
  // 건너편 강가의 철길과 지나가는 기차
  { float tr = sw.x - 7.0; if(sw.w < 0.0 && abs(tr) < 2.6){ c = mix(uEarth, uFace[1], 0.4) * (0.85 + 0.25 * step(0.5, fract(p.x / 2.2))); if(abs(abs(tr) - 1.2) < 0.22) c = mix(uFace[2], vec3(0.9), 0.3); float u = p.x + uTime * 34.0, seg = mod(u, 760.0); if(seg < 92.0 && abs(tr) < 1.9 && fract(seg / 15.4) > 0.06) c = mix(uFace[2], mix(uLight[1], vec3(1.0, 0.97, 0.86), 0.5), 0.35 + 0.65 * step(abs(tr), 1.0) * step(0.25, fract(seg / 2.6))); } }
  if(!(X || Z) && !wet) c = mix(c, mix(uLight[0], uLight[1], 0.4), pw.x * (use > 0.5 ? 0.06 : 0.15) + pw.y * 0.35);
  { float s = uSnow * (1.0 - 0.75 * uHot); vec3 white = mix(uSky[2], vec3(0.86, 0.91, 0.95), 0.72); if(!wet) c = mix(c, white * (X || Z ? 0.62 : 0.80), s * (X || Z ? 0.34 : 0.85)); }
  // 땅도 제 구역의 악기를 따라 물든다
  { int sl = int(ld.b * 255.0 + 0.5) - 1; float e = 0.0; vec3 C = uLight[1]; if(sl >= 0 && sl < 40){ vec4 h = texelFetch(uLife, ivec2(sl, 0), 0), q = texelFetch(uLife, ivec2(sl, 1), 0), r = texelFetch(uLife, ivec2(sl, 2), 0); C = uLight[sl / 10]; e = h.y > 2.5 && h.y < 3.5 ? h.z * 0.6 : exp(-q.x * (h.y > 0.5 && h.y < 1.5 ? 7.0 : 3.8)) * (0.5 + 0.5 * r.x) * (h.y > 0.5 && h.y < 1.5 ? 0.35 : 1.1); } float br = uBreath * step(h1(sb + 9.0), 0.5); c = mix(c, C, (min(e, 1.0) * (X || Z ? 0.72 : 0.58) * (1.0 - 0.7 * uHot) + br * 0.30) * (wet ? 0.5 : 1.0) * smoothstep(1100.0, 500.0, -p.y)); }
  c = mix(c, c * vec3(0.45, 0.50, 0.62), uNight * (1.0 - pw.x)); c *= 1.0 - uSolo.y * 0.62; o = vec4(air(c, vW), 1.0); k = vec4(0.5, 0.9, 0.002, 0.0);
}` });
  const q = new T.Mesh(new T.PlaneGeometry(5200, 5200), m); q.rotation.x = -Math.PI / 2; q.position.set(0, G, -1200); q.frustumCulled = false; return q;
}

// 꼴마다 인스턴스 한 벌. 곡이 바뀌면 자리표만 갈아 끼운다.
const ROOM = { box: 9000, farbox: 14000, fill: 9000, gable: 6500, tree: 9000, tank: 3600, step: 6000, palm: 6000, ell: 3400, terrace: 3400, slab: 4200, church: 1700, sign: 4200, drum: 1400, court: 1900, glass: 1200, dome: 2300, saw: 260, stack: 400, arch: 24, lantern: 1600, platform: 700, train: 240 };
function houses() {
  const g = new T.Group(), kit = forms(), all = {}, mat = material(); for (const k in kit) { const N = ROOM[k] ?? 60, geo = kit[k], at = {}; for (const n of ['aA', 'aD', 'aB', 'aT']) { at[n] = new T.InstancedBufferAttribute(new Float32Array(N * (n === 'aT' ? 1 : 4)), n === 'aT' ? 1 : 4); at[n].setUsage(T.DynamicDrawUsage); geo.setAttribute(n, at[n]); } geo.instanceCount = 0; const m = new T.Mesh(geo, mat); m.frustumCulled = false; g.add(m); all[k] = { geo, at, N, m }; }
  return { g, all, put(out) { let n = 0, tris = 0; for (const k in all) { const { geo, at, N, m } = all[k], L = out[k] ?? [], c = Math.min(N, L.length / 13); if (L.length / 13 > N) console.warn('room', k, L.length / 13); const thin = k === 'fill' || k === 'farbox', half = Math.ceil(c / 2); for (let i = 0; i < c; i++) { const o = (thin ? (i < half ? i * 2 : (i - half) * 2 + 1) : i) * 13; at.aA.array.set([L[o + 6] % 1, L[o + 7], L[o], L[o + 1]], i * 4); at.aD.array.set([L[o + 2], L[o + 3], L[o + 4], L[o + 5]], i * 4); at.aT.array[i] = L[o + 8]; at.aB.array.set([L[o + 9], L[o + 10], L[o + 11], L[o + 12]], i * 4); } for (const a of Object.values(at)) { a.clearUpdateRanges(); a.addUpdateRange(0, c * a.itemSize); a.needsUpdate = c > 0; } geo.instanceCount = c; m.visible = c > 0; n += c; tris += c * geo.tris; } this.n = n; this.tris = tris; if (this.lean) this.thin(); },
    /** 느린 기기: 먼 동네를 반으로 줄인다. 짝수 번째가 앞에 모여 있어 고르게 성기어진다 */
    lean: false, thin() { this.lean = true; for (const k of ['fill', 'farbox']) all[k].geo.instanceCount = Math.ceil((all[k].geo.instanceCount || 0) / 2); } };
}
const material = () => new T.ShaderMaterial({ glslVersion: T.GLSL3, uniforms: U, vertexShader: /* glsl */`${AIR}${GLOW} uniform vec4 uLay; in vec4 aA, aD, aB; in vec2 aF; in float aT; flat out vec2 vF; flat out float vB; flat out vec4 vG; flat out float vT; out vec3 vW, vN, vL; flat out vec4 vA, vD; flat out vec2 vP;
// 동네의 짜임: 물결치는 능선, 뭉친 언덕, 뒤로 갈수록 높은 계단, 고른 들
float lay(vec2 p){ float a = uLay.y, f = 0.016 * uLay.z; vec2 d = vec2(cos(a), sin(a)); float u = dot(p, d), v = dot(p, vec2(-d.y, d.x)); int m = int(uLay.x + 0.5); if(m == 1) return 0.55 + 1.35 * smoothstep(-0.2, 0.9, sin(u * f + uLay.w)); if(m == 2) return 0.55 + 1.7 * smoothstep(0.1, 0.8, sin(u * f * 1.3 + uLay.w) * sin(v * f * 1.3 + uLay.w * 1.7)); if(m == 3) return 0.60 + 1.2 * smoothstep(300.0, 720.0, -p.y); return 1.0; }
void main(){ vL = position * aD.xyz; vN = normalize(normal / aD.xyz); vF = aF; vA = aA; vD = aD; vP = power(aA.zw, fract(aA.x * 7.0)); vG = glow(aB, aA.x); vT = aB.x; bool tower = aA.y > 4.5 && aA.y < 5.5, plant = aA.y > 2.5 && aA.y < 3.5; if(tower) { vG.x = mix(0.05, 1.0, vG.x / 0.8); vG.y = 0.0; } else vG.x *= mix(1.0, lay(aA.zw), aB.x < -0.5 ? 0.0 : aB.x > 7.5 ? 0.6 : 0.12);
  vB = h1(floor(GRID * aA.zw / vec2(54.0, 45.0)) + 3.0); float a = aT - ${TURN.toFixed(5)}, c = cos(a), s = sin(a), y = aD.w + vL.y; vec2 q = mat2(c, -s, s, c) * vL.xz; float rise = clamp(uRise * 1.6 - 0.6 * fract(aA.x * 3.7), 0.0, 1.0);
  y += vP.y * 2.6 * step(y, 2.0) * position.y; y *= tower ? vG.x : plant ? min(1.0, vG.x * 2.0) : min(mix(1.0, uTall, 0.45) * max(vG.x, 0.05), 58.0 / max(aD.y + aD.w, 1.0)); if(!tower && !plant && y > 2.0 && aB.x > -0.5 && aB.x < 7.5){ vec2 v; int sl = slotOf(aB, v); y *= 1.0 + 0.07 * texelFetch(uLife, ivec2(sl, 0), 0).w; } y = y * rise - (1.0 - rise) * 3.0; vec4 w = vec4(aA.z + q.x, GY + y, aA.w + q.y, 1.0); vW = w.xyz; gl_Position = projectionMatrix * viewMatrix * w; }`,
    fragmentShader: /* glsl */`${AIR} in vec3 vW, vN, vL; flat in vec4 vA, vD, vG; flat in vec2 vP, vF; flat in float vT, vB; uniform float uBreath; ${OUT}
void main(){
  float s = vA.x, kind = vA.y, P = floor(vF.x + 0.5), b = texture(uBrush, vW.xz * 0.011 + vW.y * 0.01).r, dist = length(vW - cameraPosition); vec3 c;
  bool away = vT < -0.5; bool front = !away && vT < 7.5; float br = uBreath * step(h1(vec2(floor(vB * 977.0), 4.0)), 0.5), e = max(vG.y, br * 0.85), roof = max(vG.z, br * 0.7); vec3 C = away ? mix(uLight[1], uLight[0], 0.3) : uLight[int(mod(vT, 8.0))], hotC = mix(C, vec3(1.0, 0.96, 0.82), 0.38), tint = mix(uLight[int(floor(fract(s * 13.7) * 5.0))], C, away ? 0.4 : 0.72), wallA = mix(uFace[0], uFace[2], 0.30 * s) * (0.70 + 0.34 * fract(s * 5.3)), wallB = uFace[1] * (0.74 + 0.3 * fract(s * 5.3));
  // 큰 블록마다 바탕의 밝기가 다르다: 고른 천이 아니라 덩어리로 읽히게
  float tone = 0.74 + 0.46 * vB; wallA *= tone; wallB *= tone; float ty = vL.y + vD.w, on = vP.x, hot = uHot; 
  if(P == 3.0){ c = mix(mix(uFace[1], vec3(0.16, 0.36, 0.24), 0.6), mix(uFace[2], vec3(0.36, 0.58, 0.36), 0.55), step(0.25, dot(vN, vec3(-0.35, 0.75, 0.5)))) * (0.85 + 0.3 * s); c = mix(c, uWarm[1] * (0.7 + 0.4 * step(0.3, vN.y)), hot * 0.6); c = mix(c, vec3(0.86, 0.91, 0.95), uSnow * step(0.2, vN.y) * 0.8); }
  else if(P == 6.0){ c = kind > 7.5 ? mix(uLight[0], vec3(1.0, 0.95, 0.82), 0.22 + 0.25 * step(0.5, h1(vec2(floor(vL.x * 0.7), s)))) : kind > 5.5 ? vec3(0.8) : mix(tint, vec3(1.0, 0.96, 0.84), 0.25 + 0.3 * step(0.5, fract(vL.x * 0.8 + vL.y * 0.5))) * mix(0.30, 1.0, on) * (0.85 + 0.15 * step(0.3, fract(uTime * 0.13 + s))); }
  else if(P == 4.0){ c = mix(uFace[2], C, 0.30) * (vN.y > 0.3 ? 1.12 : 0.9); vec2 q = fract(vec2(vL.x + vL.z, vL.y) / 1.5); c = mix(c, uFace[1], step(min(q.x, q.y), 0.10) * 0.5); c = mix(c, mix(uLight[1], vec3(1.0, 0.97, 0.84), 0.4), on * (0.22 + 0.5 * e) * step(0.35, h1(floor(vec2(vL.x + vL.z, vL.y) / 1.5) + s * 91.0))); c = mix(c, uWarm[2], hot * 0.5); }
  else if(P == 5.0){ c = wallB * 0.55; }
  else if(P == 7.0){ float lit7 = step(0.0, dot(vN, vec3(-0.5, 0.25, 0.75))); c = mix(mix(uFace[1], uWarm[0], 0.18 + 0.34 * fract(s * 9.1)), uFace[2], 0.12 + 0.42 * lit7) * tone * (0.92 + 0.12 * lit7); c = mix(c, mix(uWarm[1], uWarm[2], 0.2 + 0.5 * lit7), hot * 0.80); c = mix(c, mix(uSky[2], vec3(0.88, 0.93, 0.97), 0.75) * (0.86 + 0.14 * lit7), uSnow * (1.0 - 0.7 * hot) * 0.92); c = mix(c, hotC, min(1.0, (0.45 + 0.55 * roof) * e)); c = mix(c, uLight[int(uFire.z)], uFire.w * 0.55 * step(length(vA.zw - uFire.xy), 330.0)); }
  else if(P == 2.0){ c = vec3(0.0); c = mix(wallA, uFace[2], 0.45) * (0.80 + 0.30 * vB) * (1.02 + 0.22 * (b - 0.5)); vec2 q = abs(vL.xz) - vD.xz * 0.5; c *= 1.0 - 0.36 * step(-0.6, max(q.x, q.y)) * step(kind, 2.5); c = mix(c, mix(uWarm[1], uWarm[2], 0.25 + 0.5 * fract(s * 7.7)), hot * 0.88); c = mix(c, mix(uSky[2], vec3(0.88, 0.93, 0.97), 0.75) * (0.86 + 0.12 * step(0.5, b)), uSnow * (1.0 - 0.7 * hot) * 0.92); if(front && hot < 0.5) c = mix(c, C * 0.55, 0.20 * (1.0 - 0.6 * uSnow)); c = mix(c, hotC, min(1.0, (0.35 + 0.65 * roof) * e * 1.05)); c = mix(c, uLight[int(uFire.z)], uFire.w * 0.55 * step(length(vA.zw - uFire.xy), 330.0)); }
  else {
    bool side = abs(vN.x) > 0.7; float u = side ? vL.z + vD.z * 0.5 : vL.x + vD.x * 0.5, W = side ? vD.z : vD.x; if(abs(vN.x) > 0.05 && abs(vN.z) > 0.05){ W = vD.x * 3.14; u = (atan(vN.x, vN.z) / 6.2832 + 0.5) * W; side = vN.x > 0.45 || vN.z < -0.2; } c = side ? wallB : wallA; if(vN.z < -0.5) c = wallB;
    c = mix(c, uWarm[1] * (side ? 0.55 : 0.8), hot * 0.0); c = mix(c, mix(uWarm[0], uSky[0], 0.18) * (side ? 0.58 : 0.80), hot * 0.92);
    // 길의 불빛이 밑동에 닿는다
    float g = 1.0 - ty / 15.0 + (b - 0.5) * 0.5; c = mix(c, mix(uLight[0], uLight[1], 0.3), on * (0.16 * step(0.0, g) + 0.18 * step(0.55, g)));
    if(P == 1.0) c = mix(c, uFace[2], 0.22 * (1.0 - hot));
    if(P == 0.0 && (kind < 2.5 || kind > 4.5)){
      float wd = kind > 1.5 ? 3.6 : kind > 0.5 ? 1.5 : 2.2, fl = kind > 0.5 && kind < 1.5 ? 2.9 : 2.3, n = max(2.0, floor(W / wd)); vec2 q = vec2(u / W * n, ty / fl), id = floor(q), f = fract(q); vec2 aa = fwidth(q) * 0.7;
      float x0 = kind > 1.5 ? 0.08 : 0.24, win = smoothstep(x0 - aa.x, x0 + aa.x, f.x) * smoothstep(1.0 - x0 + aa.x, 1.0 - x0 - aa.x, f.x) * smoothstep(0.30 - aa.y, 0.30 + aa.y, f.y) * smoothstep(0.82 + aa.y, 0.82 - aa.y, f.y) * step(vL.y, vD.y * vF.y - 0.9);
      float r = h1(id + vec2(floor(s * 991.0), side ? 31.0 : 7.0)), lit = step(r, max(mix(0.03, away ? (0.08 + 0.72 * e) * (1.0 - 0.8 * uOut * (1.0 - hot)) : ((front ? 0.10 : 0.055) + 0.36 * hot) * (1.0 - 0.9 * uOut * (1.0 - hot)), on) * (kind > 4.5 ? 2.6 : 1.0), away ? 0.0 : 0.80 * e) + vP.y * 0.6);
      // 가락: 한 음마다 몇 창이 튄다
      vec3 l = mix(tint, uLight[1], 0.35) * (0.72 + 0.34 * fract(r * 37.0)); l = mix(l, vec3(1.0, 0.95, 0.8), vP.y * 0.8); l = away ? l * (0.55 + 0.6 * e) : mix(l, hotC, min(1.0, e * 1.3));
      c = mix(c, mix(c * 0.58, l, lit), win);
    }
  }
  if(front && vN.y < 0.5 && kind < 2.5) c = mix(c, C * 0.34, 0.16 * (1.0 - uHot)); if(!away && vN.y < 0.5) c = mix(c, C * 0.96, min(1.0, e) * (0.66 + 0.16 * roof)); c = mix(c, c * vec3(0.42, 0.46, 0.58), uNight * (1.0 - on) * (1.0 - min(1.0, e * 1.5))); c *= vG.w; c = mix(c, mix(uLight[0], uLight[1], 0.35), vP.y * 0.60);
  o = vec4(air(c, away ? mix(cameraPosition, vW, vec3(0.55, 1.0, 0.55)) : mix(vW, mix(cameraPosition, vW, vec3(0.55, 1.0, 0.55)), min(1.0, e * 1.6))), 1.0); k = vec4(vN.xy * 0.5 + 0.5, fract(s * 0.97 + vN.x * 0.013 + P * 0.037 + 0.01), clamp(78.0 / dist, 0.05, 0.30) * step(dist, 900.0));
}`, side: T.DoubleSide });


function sky() {
  const m = new T.ShaderMaterial({ glslVersion: T.GLSL3, side: T.BackSide, depthWrite: false, uniforms: { ...U, uOpen: { value: 0 } }, vertexShader: `out vec3 vD; void main(){ vD = position; gl_Position = projectionMatrix * viewMatrix * vec4(position + cameraPosition, 1.0); }`,
    fragmentShader: /* glsl */`${AIR} uniform float uOpen, uStar, uMilky, uAurora, uMeteor; uniform vec3 uSun; in vec3 vD; ${OUT}
// 별: 칸마다 하나, 끝이 선 점
float stars(vec2 q, float many){ vec2 c = floor(q), f = fract(q) - 0.5; float r = h1(c), z = h1(c + 7.3); vec2 o = (vec2(h1(c + 1.7), h1(c + 4.1)) - 0.5) * 0.7; return step(r, many) * step(length(f - o), mix(0.05, 0.085, z * z * z)) * (0.55 + 0.45 * z); }
void main(){
  vec3 d = normalize(vD); float az = atan(d.x, -d.z), behind = step(1.5708, abs(az)), el = d.y; az = mix(az, sign(az) * 3.14159 - az, behind); vec2 q = vec2(az * 0.42, el * 1.25); float b = texture(uBrush, q * 0.9).r, b2 = texture(uBrush, q * 2.3 + 0.37).r;
  float e = el + (b - 0.5) * 0.05; vec3 cool = mix(fogTone(), uSky[1], smoothstep(0.02, 0.10, e)); cool = mix(cool, uSky[0], step(0.17, e)); cool = mix(cool, uSky[0] * 0.8, step(0.33, e));
  vec3 warm = e < 0.05 ? uWarm[2] : e < 0.13 ? mix(uWarm[2], uWarm[1], 0.55) : e < 0.23 ? uWarm[1] : e < 0.36 ? mix(uWarm[1], uWarm[0], 0.55) : uWarm[0];
  warm = mix(warm, mix(uSky[2], vec3(0.62, 0.84, 0.82), 0.45), step(0.40, e) * 0.45 + step(0.52, e) * 0.35); vec2 s = vec2(az - uSun.x, el - uSun.y); float sun = length(s) / uSun.z + behind * 9.0;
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
  const m = new T.ShaderMaterial({ glslVersion: T.GLSL3, transparent: true, depthWrite: false, side: T.DoubleSide, uniforms: { ...U, uRain: { value: 1 }, uFall: { value: 0 }, uYaw: { value: 0 } }, vertexShader: /* glsl */`in vec4 aP; uniform float uYaw, uFall, uRain, uSnow, uTime; out float a; out vec2 qs; void main(){ vec3 s = vec3(130.0, 210.0, 130.0); float y = 1.0 - fract(aP.y + uFall * (0.8 + 0.4 * aP.w)); vec3 p = vec3((aP.x - 0.5) * s.x, (y - 0.86) * s.y, -5.0 - aP.z * s.z); { float c = cos(uYaw), s = sin(uYaw); p.xz = vec2(c * p.x + s * p.z, c * p.z - s * p.x); } p.xz += cameraPosition.xz; p.y += cameraPosition.y + position.y * (5.0 + 5.0 * aP.w) * (1.0 - uSnow); p.x += position.y * 0.5 * (1.0 - uSnow) + uSnow * sin(uTime * (0.5 + aP.x) + aP.z * 40.0) * 2.5; qs = vec2(position.x, position.y * 2.0 - 1.0) * uSnow; vec4 v = viewMatrix * vec4(p, 1.0); float fl = (0.16 + 0.20 * aP.w) * (1.0 + -v.z * 0.012); v.x += position.x * mix(0.022 * (1.0 + -v.z * 0.022), fl, uSnow); v.y += (position.y * 2.0 - 1.0) * fl * uSnow; a = mix(0.12 + 0.24 * aP.w, 0.62 + 0.3 * aP.w, uSnow) * step(aP.w, uRain * 1.01); gl_Position = projectionMatrix * v; }`,
    fragmentShader: `precision highp float; uniform vec3 uLight[5]; in float a; in vec2 qs; ${OUT} void main(){ if(a < 0.01 || length(qs) > 0.9) discard; o = vec4(mix(vec3(0.80, 0.93, 0.95), uLight[4], 0.2), a); k = vec4(0.5, 0.5, 0.001, 0.0); }` });
  const q = new T.Mesh(g, m); q.frustumCulled = false; q.renderOrder = 9; return q;
}

const W = { uRiver: { value: new T.Vector4() }, uCanal: { value: new T.Vector4() }, uDia: { value: new T.Vector4() }, uLot: { value: Array.from({ length: 5 }, () => new T.Vector4()) }, uMall: { value: new T.Vector4() }, uTilt: { value: 0 }, uLand: { value: null } };
export function town(scene, spots, tall) {
  const s = sky(), gr = ground(), h = houses(), c = clouds(), r = rain(), land = (W.uLand.value = new T.DataTexture(new Uint8Array(SX * SZ * 4), SX, SZ)); scene.add(s, gr, h.g, c.g, r); let job = null; lots(tall).forEach((b, i) => W.uLot.value[i].set(b.x, b.z, b.hx, b.hz));
  // 악기 구역의 가운데를 잡을 자리들
  const blocks = []; for (let x = -720; x < 720; x += 14) for (let z = -400; z < -180; z += 12) { const q = district(x, z, spots, tall); if (q.t >= 0 && !q.side) blocks.push({ ...q, x, z }); }
  return { h, blocks, sky: s, clouds: c.g, rain: r,
    /** 새 동네를 짜기 시작한다. at에 갈아 끼운다. */
    lay(key, genre, slots, at, now = false) { const w = waters(key, genre, spots, tall); job = { w, it: plan(key, genre, spots, tall, slots, w), at, got: null }; if (now) { this.work(1e9); this.swap(); } },
    work(ms) { if (!job || job.got) return; const t0 = performance.now(); do { const x = job.it.next(); if (x.done) job.got = x.value; } while (!job.got && performance.now() - t0 < ms); },
    swap() { this.work(1e9); const { w, got } = job; job = null; h.put(got.out); this.roof = roofs(got.out, 1 + 0.45 * Math.max(0, U.uTall.value - 1)); this.w = w; W.uRiver.value.fromArray(w.river); W.uCanal.value.fromArray(w.canal); W.uDia.value.fromArray(w.dia); W.uTilt.value = w.tilt; W.uMall.value.set(w.mall.x, w.mall.z, w.mall.hx, w.mall.hz); land.image.data.set(got.land); land.needsUpdate = true; },
    update(dt, t, { open, wet, solo = 0, air = 0, yaw = 0 }) { r.material.uniforms.uYaw.value = yaw; if (job) { this.work(3); if (t >= job.at) this.swap(); } s.material.uniforms.uOpen.value = open; c.m.uniforms.uAway.value = open * 0.35 + solo * 0.5 + air; r.material.uniforms.uRain.value = wet; r.material.uniforms.uFall.value += dt * (1.05 - 0.97 * U.uSnow.value); for (const q of c.g.children) q.position.x = q.userData.x + Math.sin(t * 0.03 * q.userData.v) * 14; } };
}
